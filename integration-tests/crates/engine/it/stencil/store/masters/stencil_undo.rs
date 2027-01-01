//! The edits of a stencil open for editing as steps of the drawing's one history, through `Session::execute` as the control channel, the CLI and MCP call the commands:
//! what `edit.undo` and `edit.redo` take back and put again, what goes with a stencil that ends, and the shapes taken off the page into a master.
//!
//! Each test names the wrong result it catches.

use diacraft_doc::Document;
use diacraft_engine::Session;
use diacraft_engine::test_support::{active_id, set_side_history_limits, side_document, side_redo_steps, side_undo_steps};
use serde_json::{Value, json};

use crate::draw::shapes::edit::id_of;
use crate::stencil::store::document_stencil::drawing;
use crate::stencil::store::stencil_open::{Dir, open, refusal, stencil_bytes};
use crate::{blank_session, check_session, run};

/// The step that New Master makes.
const NEW: &str = "New Master";
/// The step that a rename makes.
const RENAME: &str = "Master Properties";
/// The step that shapes made a master make.
const DROP: &str = "Drop On Stencil";
/// The words that refuse an Undo or a Redo in a stencil itself.
const ONE_DOOR: &str = "A change of a stencil is a step of the drawing: undo it there.";

// ---------------------------------------------------------------------------------------------------------------------------------- helpers

/// The id of the stencil `id` as a document.
pub(super) fn document_id(id: &str) -> String {
    format!("stencil:{id}")
}

/// A new stencil open for editing that holds the empty master `name` → its id.
fn stencil_with(s: &mut Session, name: &str) -> String {
    let id = run(s, "stencil.new", json!({"units": "us"}))["id"].as_str().unwrap().to_owned();
    run(s, "master.new", json!({"stencil": id, "name": name}));
    id
}

/// A blank drawing and two stencils open for editing: the first holds the master Crate, the second Pipe.
pub(super) fn two_stencils() -> (Session, String, String) {
    let mut s = blank_session();
    let one = stencil_with(&mut s, "Crate");
    let two = stencil_with(&mut s, "Pipe");
    (s, one, two)
}

fn rename(s: &mut Session, stencil: &str, from: &str, to: &str) {
    run(s, "master.rename", json!({"stencil": stencil, "master": from, "name": to}));
}

/// Draws a rectangle on the page of the active document → its `ID`.
pub(super) fn draw(s: &mut Session) -> u32 {
    id_of(&run(s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[2.0, 2.0], [4.0, 3.0]]})))
}

pub(super) fn undo(s: &mut Session) -> Value {
    run(s, "edit.undo", json!({}))
}

pub(super) fn redo(s: &mut Session) -> Value {
    run(s, "edit.redo", json!({}))
}

/// The names of the steps of the active document's history, `(undo, redo)`, the next one first in each.
pub(super) fn labels(s: &mut Session) -> (Vec<String>, Vec<String>) {
    let answer = run(s, "edit.history", json!({}));
    let list = |key: &str| answer[key].as_array().unwrap().iter().map(|label| label.as_str().unwrap().to_owned()).collect();
    (list("undo"), list("redo"))
}

/// How many steps the stencil `id` has to undo and to redo in its own history.
pub(super) fn steps(s: &Session, id: &str) -> (usize, usize) {
    (side_undo_steps(s, &document_id(id)).unwrap(), side_redo_steps(s, &document_id(id)).unwrap())
}

/// The masters the stencil `id` lists in `stencil.list`.
fn listed(s: &mut Session, id: &str) -> Vec<String> {
    let list = run(s, "stencil.list", json!({}));
    let stencil = list["stencils"].as_array().unwrap().iter().find(|stencil| stencil["id"] == id).cloned().unwrap_or_else(|| panic!("no {id}"));
    stencil["masters"].as_array().unwrap().iter().map(|master| master["name"].as_str().unwrap().to_owned()).collect()
}

/// Whether the document `id` has unsaved changes, as `document.list` says it.
fn unsaved(s: &mut Session, id: &str) -> bool {
    let list = run(s, "document.list", json!({}));
    let entry = list["documents"].as_array().unwrap().iter().find(|entry| entry["id"] == id).cloned().unwrap_or_else(|| panic!("no {id}"));
    entry["unsaved"].as_bool().unwrap()
}

/// How many shapes the page of the drawing holds.
fn on_page(s: &Session) -> usize {
    s.drawing_document().unwrap().page(1).unwrap().shapes.len()
}

/// The drawing and the documents of the stencils `ids`, as they are now.
pub(super) fn all(s: &Session, ids: &[&str]) -> Vec<Document> {
    std::iter::once("drawing".to_owned()).chain(ids.iter().map(|id| document_id(id))).map(|id| side_document(s, &id).unwrap()).collect()
}

// ------------------------------------------------------------------------------------------------------------------------------ undo and redo

/// `edit.undo` gives a master of a stencil its old name back, in the listing too, and `edit.redo` the new one. The drawing stays the very document it was, so a drawing that was saved is
/// still saved, and the answer names no selection. Catches an Undo that takes a step of the drawing in its place and one that marks the drawing as changed.
#[test]
fn the_drawings_undo_takes_back_a_rename_in_a_stencil() {
    let (mut s, one, _) = two_stencils();
    let (version, was_unsaved) = (s.drawing_version(), s.drawing_is_dirty());
    rename(&mut s, &one, "Crate", "Box");
    assert_eq!(listed(&mut s, &one), ["Box"]);
    assert_eq!(undo(&mut s), json!({"label": RENAME}), "the step under its own name, with nothing to select");
    assert_eq!(listed(&mut s, &one), ["Crate"]);
    assert_eq!(redo(&mut s), json!({"label": RENAME}));
    assert_eq!(listed(&mut s, &one), ["Box"]);
    assert!(s.drawing_version().ptr_eq(&version), "the drawing is the very document it was");
    assert_eq!(s.drawing_is_dirty(), was_unsaved);
    assert_eq!(active_id(&s), "drawing");
    check_session(&s).unwrap();
}

/// A stencil read from a file is as its file has it once its only change is undone, and changed once it is put again. Catches a mark that an Undo leaves.
#[test]
fn a_stencil_whose_change_is_undone_is_saved_again() {
    let dir = Dir::new();
    let path = dir.write("shapes.vssx", &stencil_bytes());
    let mut s = blank_session();
    let id = open(&mut s, &path)["id"].as_str().unwrap().to_owned();
    run(&mut s, "stencil.edit", json!({"stencil": id}));
    rename(&mut s, &id, "Process", "Task");
    assert!(unsaved(&mut s, &document_id(&id)));
    undo(&mut s);
    assert!(!unsaved(&mut s, &document_id(&id)));
    redo(&mut s);
    assert!(unsaved(&mut s, &document_id(&id)));
}

/// A shape drawn, a rename in one stencil, a shape drawn and a delete in another are four entries of the drawing's Undo list in this order. Four Undos and four Redos give each state again, one
/// at a time and all at once. Catches steps that are taken out of their order and a stencil's step that takes one of the drawing along.
#[test]
fn steps_of_the_drawing_and_of_two_stencils_undo_in_the_order_they_were_made() {
    let (mut s, one, two) = two_stencils();
    let ids = [one.as_str(), two.as_str()];
    let earlier = labels(&mut s).0.len();
    let mut states = vec![all(&s, &ids)];
    draw(&mut s);
    let drawn = labels(&mut s).0[0].clone();
    states.push(all(&s, &ids));
    rename(&mut s, &one, "Crate", "Box");
    states.push(all(&s, &ids));
    draw(&mut s);
    states.push(all(&s, &ids));
    run(&mut s, "master.delete", json!({"stencil": two, "masters": ["Pipe"]}));
    states.push(all(&s, &ids));
    assert_eq!(labels(&mut s).0[..4], ["Delete Master".to_owned(), drawn.clone(), RENAME.to_owned(), drawn]);
    assert_eq!(labels(&mut s).0.len(), earlier + 4);
    for at in (0..4).rev() {
        undo(&mut s);
        assert!(all(&s, &ids) == states[at], "after the undo to {at}");
    }
    for (at, state) in states.iter().enumerate().skip(1) {
        redo(&mut s);
        assert!(all(&s, &ids) == *state, "after the redo to {at}");
    }
    run(&mut s, "edit.undo", json!({"steps": 4}));
    assert!(all(&s, &ids) == states[0], "four at once");
    run(&mut s, "edit.redo", json!({"steps": 4}));
    assert!(all(&s, &ids) == states[4]);
}

/// A new edit, of the drawing or of a stencil, ends the redo steps of the drawing and of every stencil. Catches a stencil that keeps a step to redo which nothing can reach.
#[test]
fn a_new_edit_ends_the_redo_steps_of_every_stencil() {
    for in_a_stencil in [false, true] {
        let (mut s, one, two) = two_stencils();
        rename(&mut s, &one, "Crate", "Box");
        rename(&mut s, &two, "Pipe", "Tube");
        run(&mut s, "edit.undo", json!({"steps": 2}));
        assert_eq!((steps(&s, &one), steps(&s, &two)), ((1, 1), (1, 1)));
        if in_a_stencil {
            run(&mut s, "master.new", json!({"stencil": one}));
        } else {
            draw(&mut s);
        }
        assert_eq!(labels(&mut s).1, Vec::<String>::new(), "nothing to redo in the drawing");
        assert_eq!((steps(&s, &one).1, steps(&s, &two).1), (0, 0), "nor in a stencil");
        assert!(refusal(&mut s, "edit.redo", json!({})).contains("nothing to redo"));
        assert_eq!((listed(&mut s, &one)[0].as_str(), listed(&mut s, &two)[0].as_str()), ("Crate", "Pipe"));
    }
}

// --------------------------------------------------------------------------------------------------------------------------- a stencil that ends

/// A stencil that is closed takes its steps out of the drawing's undo and redo steps, and the drawing's own and another stencil's stay. Catches a step that an Undo cannot take, as its stencil
/// is gone.
#[test]
fn closing_a_stencil_takes_its_steps_and_leaves_the_drawings() {
    let (mut s, one, two) = two_stencils();
    draw(&mut s);
    let drawn = labels(&mut s).0[0].clone();
    rename(&mut s, &one, "Crate", "Box");
    draw(&mut s);
    rename(&mut s, &one, "Box", "Bin");
    rename(&mut s, &two, "Pipe", "Tube");
    run(&mut s, "edit.undo", json!({"steps": 3}));
    let drawing = side_document(&s, "drawing").unwrap();
    run(&mut s, "stencil.close", json!({"id": one, "discard": true}));
    assert_eq!(labels(&mut s), (vec![drawn.clone(), NEW.to_owned()], vec![drawn, RENAME.to_owned()]));
    assert!(side_document(&s, "drawing").unwrap() == drawing, "the drawing is as it was");
    run(&mut s, "edit.redo", json!({"steps": 2}));
    assert_eq!((on_page(&s), listed(&mut s, &two)), (2, vec!["Tube".to_owned()]));
    run(&mut s, "edit.undo", json!({"steps": 4}));
    assert_eq!((on_page(&s), listed(&mut s, &two)), (0, Vec::new()));
    check_session(&s).unwrap();
}

/// The end of the editing with the changes dropped takes the stencil's steps out as a close does. Catches a step of a stencil that is open to read only.
#[test]
fn ending_the_editing_of_a_stencil_takes_its_steps_and_leaves_the_drawings() {
    let dir = Dir::new();
    let path = dir.write("shapes.vssx", &stencil_bytes());
    let mut s = blank_session();
    let id = open(&mut s, &path)["id"].as_str().unwrap().to_owned();
    run(&mut s, "stencil.edit", json!({"stencil": id}));
    rename(&mut s, &id, "Process", "Task");
    draw(&mut s);
    let drawn = labels(&mut s).0[0].clone();
    rename(&mut s, &id, "Decision", "Choice");
    undo(&mut s);
    run(&mut s, "stencil.edit", json!({"stencil": id, "on": false, "discard": true}));
    assert_eq!(labels(&mut s), (vec![drawn], Vec::new()));
    undo(&mut s);
    assert_eq!((on_page(&s), listed(&mut s, &id)[0].as_str()), (0, "Process"));
}

/// Another drawing in place of this one leaves the stencil its changes and its unsaved mark, and nothing to undo: its steps went with the old drawing. Catches a new drawing whose Undo changes
/// what was done beside the old one.
#[test]
fn another_drawing_leaves_the_stencil_changed_and_with_nothing_to_undo() {
    let (mut s, one, _) = two_stencils();
    rename(&mut s, &one, "Crate", "Box");
    rename(&mut s, &one, "Box", "Bin");
    undo(&mut s);
    run(&mut s, "file.new", json!({}));
    assert_eq!(labels(&mut s), (Vec::new(), Vec::new()));
    assert!(refusal(&mut s, "edit.undo", json!({})).contains("nothing to undo"));
    assert_eq!((listed(&mut s, &one), steps(&s, &one)), (vec!["Box".to_owned()], (0, 0)));
    assert!(unsaved(&mut s, &document_id(&one)));
    rename(&mut s, &one, "Box", "Case");
    undo(&mut s);
    assert_eq!(listed(&mut s, &one), ["Box"], "what is done from then on is undone");
}

/// The same for the window, which reads a drawing into a session of its own and takes the stencils over. Catches a step that comes along without a place in the new drawing's list, and one that
/// stays in the list of a drawing whose stencil has gone.
#[test]
fn a_session_that_takes_the_stencils_over_has_nothing_of_theirs_to_undo() {
    let (mut s, one, _) = two_stencils();
    draw(&mut s);
    let drawn = labels(&mut s).0[0].clone();
    rename(&mut s, &one, "Crate", "Box");
    let mut other = blank_session();
    other.carry_editable_stencils(&mut s).unwrap();
    assert_eq!(labels(&mut other), (Vec::new(), Vec::new()));
    assert_eq!((listed(&mut other, &one), steps(&other, &one)), (vec!["Box".to_owned()], (0, 0)));
    assert!(unsaved(&mut other, &document_id(&one)));
    assert_eq!(labels(&mut s).0, [drawn], "and the old session keeps the drawing's own");
}

// ------------------------------------------------------------------------------------------------------------------------------------- limits

/// A stencil past its limit of steps loses the oldest in both lists, and the drawing's own step under it stays. A drawing past its limit takes the oldest step of the stencil too. Catches two
/// lists that no longer say the same, where an Undo takes back another step than it names.
#[test]
fn a_stencil_past_its_limit_loses_the_oldest_step_in_both() {
    let (mut s, one, two) = two_stencils();
    run(&mut s, "stencil.close", json!({"id": two, "discard": true}));
    draw(&mut s);
    let drawn = labels(&mut s).0[0].clone();
    set_side_history_limits(&mut s, &document_id(&one), 8, u64::MAX).unwrap();
    for _ in 0..10 {
        run(&mut s, "master.new", json!({"stencil": one}));
    }
    let (list, _) = labels(&mut s);
    assert_eq!((list.len(), steps(&s, &one).0), (9, 8));
    assert_eq!((list[7].as_str(), list[8].as_str()), (NEW, drawn.as_str()));
    run(&mut s, "edit.undo", json!({"steps": 8}));
    assert_eq!(listed(&mut s, &one), ["Crate", "Master.0", "Master.1"], "the two oldest are there to stay");
    run(&mut s, "edit.redo", json!({"steps": 8}));

    s.set_history_limits(8, u64::MAX);
    assert_eq!((labels(&mut s).0.len(), steps(&s, &one).0), (8, 8), "the drawing's own step was the oldest");
    draw(&mut s);
    draw(&mut s);
    let (list, _) = labels(&mut s);
    assert_eq!((list.len(), steps(&s, &one).0), (8, 6), "two steps of the stencil made room");
    run(&mut s, "edit.undo", json!({"steps": 8}));
    assert_eq!((listed(&mut s, &one).len(), steps(&s, &one)), (5, (0, 6)));
    check_session(&s).unwrap();
}

/// A person who keeps no steps keeps none of a stencil either, and one who keeps a single step gets a whole one back. Catches the page's half of a step let go of for the stencil's.
#[test]
fn a_person_who_keeps_one_step_or_none_has_as_many_of_a_stencil() {
    let (mut s, one, _) = two_stencils();
    let shape = draw(&mut s);
    s.set_max_undos(1);
    let taken = json!({"stencil": one, "page": 1, "shapes": [shape], "take": true});
    run(&mut s, "master.from_shapes", taken);
    assert_eq!((labels(&mut s).0, steps(&s, &one)), (vec![DROP.to_owned()], (1, 0)));
    undo(&mut s);
    assert_eq!((on_page(&s), listed(&mut s, &one)), (1, vec!["Crate".to_owned()]));
    s.set_max_undos(0);
    rename(&mut s, &one, "Crate", "Box");
    assert_eq!((labels(&mut s), steps(&s, &one)), ((Vec::new(), Vec::new()), (0, 0)));
}

/// A step the program made for nobody to see, to write a file of My Shapes that is not open for editing, is no step of the drawing, and leaves its redo steps. Catches an Add to My Shapes that
/// ends what a person could redo.
#[test]
fn masters_added_to_a_file_that_is_not_open_are_no_step_of_the_drawing() {
    let mut s = blank_session();
    draw(&mut s);
    draw(&mut s);
    undo(&mut s);
    let before = labels(&mut s);
    run(&mut s, "master.add_to_my_shapes", json!({"stencil": "basic", "masters": ["Rectangle"], "to": "favorites"}));
    assert_eq!(labels(&mut s), before);
    redo(&mut s);
    assert_eq!(on_page(&s), 2);
}

// -------------------------------------------------------------------------------------------------------------------------- one door for an Undo

/// `document.run` of `edit.undo` and of `edit.redo` in a stencil is refused in words, and changes nothing. Catches a second way that would leave the drawing's list with a step already taken.
#[test]
fn undo_in_a_stencil_itself_is_refused_in_words() {
    let (mut s, one, _) = two_stencils();
    rename(&mut s, &one, "Crate", "Box");
    rename(&mut s, &one, "Box", "Bin");
    undo(&mut s);
    let before = (labels(&mut s), steps(&s, &one));
    for command in ["edit.undo", "edit.redo"] {
        let words = refusal(&mut s, "document.run", json!({"document": document_id(&one), "command": command}));
        assert!(words.contains(ONE_DOOR), "{command}: {words}");
    }
    assert_eq!((labels(&mut s), steps(&s, &one), listed(&mut s, &one)), (before.0, before.1, vec!["Box".to_owned()]));
}

/// The Update of a stencil's master is one step of the drawing, Master Changes, and one Undo gives the master back. Catches an Update that no Undo of the drawing reaches.
#[test]
fn an_update_of_a_stencils_master_is_one_step_of_the_drawing() {
    let (mut s, one, _) = two_stencils();
    let (version, before) = (s.drawing_version(), labels(&mut s).0);
    run(&mut s, "master.edit", json!({"stencil": one, "master": "Crate"}));
    draw(&mut s);
    draw(&mut s);
    run(&mut s, "master.close", json!({"update": true}));
    let (list, _) = labels(&mut s);
    assert_eq!((list[0].as_str(), &list[1..]), ("Master Changes", &before[..]), "one step for both shapes");
    let shapes = |s: &Session| side_document(s, &document_id(&one)).unwrap().masters.iter().map(|master| master.shapes.len()).collect::<Vec<_>>();
    assert_eq!(shapes(&s), [2]);
    undo(&mut s);
    assert_eq!(shapes(&s), [0]);
    redo(&mut s);
    assert_eq!(shapes(&s), [2]);
    assert!(s.drawing_version().ptr_eq(&version));
}

/// A master that shapes of its stencil use is deleted, or cut, in one step of the drawing: one Undo gives the master back and makes the shapes its instances again, and a Redo makes them plain.
/// Catches a delete that no Undo of the drawing reaches, and one whose shapes come back without their master.
#[test]
fn a_master_in_use_in_a_stencil_is_deleted_in_one_step_that_one_undo_takes_back() {
    for (command, by_key, label) in [("master.delete", false, "Delete Master"), ("master.delete", true, "Delete"), ("master.cut", false, "Cut")] {
        let mut s = drawing();
        let id = run(&mut s, "stencil.new", json!({"units": "us"}))["id"].as_str().unwrap().to_owned();
        run(&mut s, "master.copy_to", json!({"from": "document", "masters": ["Box"], "stencil": id}));
        let place = json!({"stencil": "document", "master": "Box", "page": 1, "x": 3.0, "y": 3.0});
        let dropped = run(&mut s, "document.run", json!({"document": document_id(&id), "command": "shape.drop", "params": place}));
        let shape = id_of(&dropped["result"]);
        let (version, ids) = (s.drawing_version(), [id.as_str()]);
        let link = |s: &Session| {
            let stencil = side_document(s, &document_id(&id)).unwrap();
            stencil.page(1).unwrap().shapes.iter().find(|held| held.id == shape).unwrap().master
        };
        let (before, earlier) = (all(&s, &ids), labels(&mut s).0);
        assert!(link(&s).is_some(), "the fixture: an instance of Box");
        let mut params = json!({"stencil": id, "masters": ["Box"]});
        if by_key {
            params["by_key"] = json!(true);
        }
        run(&mut s, command, params);
        let after = all(&s, &ids);
        let (steps, _) = labels(&mut s);
        assert_eq!((link(&s), steps[0].as_str(), &steps[1..]), (None, label, &earlier[..]), "one step");
        assert_eq!(undo(&mut s), json!({"label": label}));
        assert!(all(&s, &ids) == before, "{label}: the master and its instance are back");
        redo(&mut s);
        assert!(all(&s, &ids) == after, "{label}: and plain again");
        assert!(s.drawing_version().ptr_eq(&version), "{label}: the drawing is the very document it was");
    }
}

/// Whether the Document Stencil shows is no step: it leaves the redo steps of a stencil, and an Undo or a Redo in a stencil leaves it as it is. Catches a setting that ends a Redo, and an Undo
/// that turns it.
#[test]
fn showing_the_document_stencil_is_no_step_beside_a_stencils() {
    let (mut s, one, _) = two_stencils();
    rename(&mut s, &one, "Crate", "Box");
    undo(&mut s);
    let before = labels(&mut s);
    run(&mut s, "document_stencil.set", json!({"on": true}));
    assert_eq!((labels(&mut s), steps(&s, &one)), (before, (1, 1)));
    redo(&mut s);
    assert_eq!((listed(&mut s, &one), run(&mut s, "document_stencil.settings", json!({}))["on"].clone()), (vec!["Box".to_owned()], json!(true)));
}

/// With a master window in front `edit.undo` is the window's own, and `document.run` in the drawing takes back the stencil's step. What a stencil gets while the window is in front is a step of
/// the drawing and not of the window. Catches a step that goes into the list of the document in front.
#[test]
fn a_master_window_in_front_keeps_its_own_undo() {
    let (mut s, one, two) = two_stencils();
    rename(&mut s, &one, "Crate", "Box");
    run(&mut s, "master.edit", json!({"stencil": two, "master": "Pipe"}));
    draw(&mut s);
    let drawn = labels(&mut s).0;
    assert_eq!(drawn.len(), 1);
    rename(&mut s, &one, "Box", "Bin");
    assert_eq!(labels(&mut s).0, drawn, "no step of the window");
    undo(&mut s);
    assert_eq!((labels(&mut s).0, listed(&mut s, &one)), (Vec::new(), vec!["Bin".to_owned()]), "the window's own step");
    let window = active_id(&s);
    let answer = run(&mut s, "document.run", json!({"document": "drawing", "command": "edit.undo", "params": {"steps": 2}}));
    assert_eq!(answer["result"]["label"], RENAME);
    assert_eq!((listed(&mut s, &one), active_id(&s)), (vec!["Crate".to_owned()], window));
    check_session(&s).unwrap();
}

/// A command that fails after it changed a stencil leaves both lists as they were. Catches a step of the drawing for a change that was taken back.
#[test]
fn a_command_that_fails_leaves_both_lists_as_they_were() {
    let (mut s, one, _) = two_stencils();
    let shape = draw(&mut s);
    rename(&mut s, &one, "Crate", "Box");
    undo(&mut s);
    let before = (labels(&mut s), steps(&s, &one), all(&s, &[&one]));
    let words = refusal(&mut s, "master.from_shapes", json!({"stencil": one, "page": 1, "shapes": [shape], "name": "crate", "take": true}));
    assert!(words.contains("is taken"), "{words}");
    assert!((labels(&mut s), steps(&s, &one), all(&s, &[&one])) == before, "the shape is on its page, and the rename is there to redo");
}

// ------------------------------------------------------------------------------------------------------------------- shapes taken into a stencil

/// With `take` the shapes leave the page as the master is added, in one step, Drop On Stencil: one Undo gives both back and answers the shapes to select. It is the same for the Document
/// Stencil, which is the drawing's own. Catches two steps, a master that an Undo leaves in the stencil, and a shape that comes back without its glue.
#[test]
fn shapes_taken_into_a_stencil_leave_the_page_and_one_undo_brings_them_back() {
    let mut s = drawing();
    let one = stencil_with(&mut s, "Crate");
    let (left, right) =
        (draw(&mut s), id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[6.0, 2.0], [7.0, 3.0]]}))));
    run(&mut s, "connector.add", json!({"from": {"id": left}, "to": {"id": right}}));
    for stencil in [one.as_str(), "document"] {
        let ids: &[&str] = &[&one];
        let (before, list, masters) = (all(&s, ids), labels(&mut s).0, s.document().unwrap().masters.len());
        let made = run(&mut s, "master.from_shapes", json!({"stencil": stencil, "page": 1, "shapes": [left, right], "take": true}));
        assert_eq!((&made["taken"]["deleted"], made["taken"]["connectors_deleted"].as_array().map(Vec::len)), (&json!(3), Some(1)), "{made}");
        let after = all(&s, ids);
        assert!(s.document().unwrap().page(1).unwrap().shapes.iter().all(|shape| shape.id != left && shape.id != right), "off the page");
        let (in_stencil, in_drawing) = if stencil == "document" { (1, masters + 1) } else { (2, masters) };
        assert_eq!((after[1].masters.len(), after[0].masters.len()), (in_stencil, in_drawing), "{stencil}");
        let (now, _) = labels(&mut s);
        assert_eq!((now[0].as_str(), &now[1..]), (DROP, &list[..]), "one step");
        let undone = undo(&mut s);
        assert_eq!((&undone["label"], &undone["selected"]), (&json!(DROP), &json!([left, right])));
        assert!(all(&s, ids) == before, "{stencil}: both are back");
        redo(&mut s);
        assert!(all(&s, ids) == after, "{stencil}: both went again");
        undo(&mut s);
    }
    let made = run(&mut s, "master.from_shapes", json!({"stencil": one, "page": 1, "shapes": [left], "take": false}));
    assert_eq!(made.get("taken"), None, "without `take` the page is as it was");
    assert!(s.document().unwrap().page(1).unwrap().shapes.iter().any(|shape| shape.id == left));
    assert_eq!(labels(&mut s).0[0], DROP);
    check_session(&s).unwrap();
}

/// A shape locked against deletion, or on a locked layer, refuses the whole call in words, and nothing changes. Without `take` it is copied all the same. Catches a shape that a lock keeps and that leaves the page, and
/// a master made of the others.
#[test]
fn a_locked_shape_is_not_taken() {
    for by_layer in [false, true] {
        let (mut s, one, _) = two_stencils();
        let (free, locked) = (draw(&mut s), draw(&mut s));
        if by_layer {
            run(&mut s, "layer.add", json!({"name": "Held"}));
            run(&mut s, "layer.assign", json!({"ids": [locked], "layers": ["Held"]}));
            run(&mut s, "layer.set", json!({"layer": "Held", "lock": true}));
        } else {
            run(&mut s, "sheet.set_cell", json!({"id": locked, "cell": "LockDelete", "formula": "1"}));
        }
        let before = (labels(&mut s), all(&s, &[&one]));
        for stencil in [one.as_str(), "document"] {
            let words = refusal(&mut s, "master.from_shapes", json!({"stencil": stencil, "page": 1, "shapes": [free, locked], "take": true}));
            assert!(words.contains("lock"), "{words}");
            assert!((labels(&mut s), all(&s, &[&one])) == before, "{stencil}: nothing changed");
        }
        run(&mut s, "master.from_shapes", json!({"stencil": one, "page": 1, "shapes": [free, locked]}));
        assert_eq!((on_page(&s), listed(&mut s, &one).len()), (2, 2));
    }
}

/// Shapes of a master window are taken as well: they leave the window's page in a step of the window, and the master is a step of the drawing. Catches a step in the wrong list.
#[test]
fn shapes_taken_from_a_master_window_are_a_step_of_the_window_and_one_of_the_drawing() {
    let (mut s, one, two) = two_stencils();
    let before = labels(&mut s).0;
    run(&mut s, "master.edit", json!({"stencil": two, "master": "Pipe"}));
    let shape = draw(&mut s);
    run(&mut s, "master.from_shapes", json!({"stencil": one, "page": 1, "shapes": [shape], "take": true}));
    assert_eq!((s.document().unwrap().page(1).unwrap().shapes.len(), listed(&mut s, &one).len()), (0, 2));
    assert_eq!(labels(&mut s).0[0], DROP);
    undo(&mut s);
    assert_eq!((s.document().unwrap().page(1).unwrap().shapes.len(), listed(&mut s, &one).len()), (1, 2));
    run(&mut s, "document.activate", json!({"document": "drawing"}));
    let (now, _) = labels(&mut s);
    assert_eq!((now[0].as_str(), &now[1..]), (DROP, &before[..]));
    undo(&mut s);
    assert_eq!(listed(&mut s, &one), ["Crate"]);
}
