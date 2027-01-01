//! A BPMN Text Annotation tied to a shape by its own leader (M8 and M12; `docs/commands/containers.md`): the drag of its
//! handle, what goes along with the shape it points at, and the three formats. The figure of the note is in `unit-tests/crates/engine/src/stencil/families/drawn/bpmn/note.rs`.

use diacraft_doc::{CellAddr, Owner, Resolver, RowKey, SheetRef};
use diacraft_engine::{EngineError, Session};
use serde_json::{Value as Json, json};

use crate::draw::shapes::edit::{doc, drop_shape, id_of, num, route};
use crate::support::native_common::Dir;
use crate::{blank_session, check_session, run, snapshot};

const NOTE: &str = "bpmn.text-annotation";
const TASK: &str = "bpmn.task";
/// Where the task and the note stand: the note above the task and to its left.
const TASK_AT: (f64, f64) = (5.0, 4.0);
const NOTE_AT: (f64, f64) = (3.0, 6.0);

type P = (f64, f64);

fn is_near(a: P, b: P) -> bool {
    (a.0 - b.0).abs() < 1.0e-6 && (a.1 - b.1).abs() < 1.0e-6
}

fn pin(s: &Session, id: u32) -> P {
    (num(doc(s), id, "PinX"), num(doc(s), id, "PinY"))
}

fn is_there(s: &Session, id: u32) -> bool {
    doc(s).find_shape(Owner::Page(1), id).is_some()
}

fn list(s: &mut Session, id: u32) -> Json {
    run(s, "callout.list", json!({"id": id, "page": 1}))
}

fn target(s: &mut Session, id: u32) -> Option<u32> {
    list(s, id)["target"].as_u64().and_then(|id| u32::try_from(id).ok())
}

fn notes_of(s: &mut Session, id: u32) -> Vec<u32> {
    ids(&list(s, id)["callouts"])
}

fn ids(list: &Json) -> Vec<u32> {
    list.as_array().unwrap().iter().map(|id| u32::try_from(id.as_u64().unwrap()).unwrap()).collect()
}

fn end(s: &mut Session, id: u32) -> P {
    let tip = list(s, id)["tip"].clone();
    (tip[0].as_f64().unwrap(), tip[1].as_f64().unwrap())
}

/// The drag of the note's yellow handle to a place of the page.
fn drag(s: &mut Session, note: u32, (x, y): P) -> Json {
    run(s, "shape.move_control", json!({"id": note, "page": 1, "row": "Association", "x": x, "y": y}))
}

/// A task and a note whose handle was dragged onto it.
fn tied() -> (Session, u32, u32) {
    let mut s = blank_session();
    let task = drop_shape(&mut s, TASK, TASK_AT.0, TASK_AT.1);
    let note = drop_shape(&mut s, NOTE, NOTE_AT.0, NOTE_AT.1);
    drag(&mut s, note, TASK_AT);
    (s, task, note)
}

/// The value of a `User` row of a shape, its own or its master's.
fn user(s: &Session, id: u32, row: &str) -> f64 {
    let at = doc(s).find_shape(Owner::Page(1), id).unwrap();
    let address = CellAddr::in_row("User", None, RowKey::name(row), "Value");
    let found = Resolver::new(doc(s)).resolve(&SheetRef::Shape(at), &address).unwrap();
    found.value.cell.and_then(|cell| cell.value.as_ref()).and_then(|value| value.number()).unwrap()
}

#[test]
fn the_handle_dragged_onto_a_task_ties_the_note_to_it_in_one_step() {
    let mut s = blank_session();
    let task = drop_shape(&mut s, TASK, TASK_AT.0, TASK_AT.1);
    let note = drop_shape(&mut s, NOTE, NOTE_AT.0, NOTE_AT.1);
    let before = snapshot(&s);
    let moved = drag(&mut s, note, TASK_AT);
    assert_eq!((moved["changed"].as_bool(), moved["law"].as_str()), (Some(true), Some(NOTE)), "{moved}");
    assert_eq!((target(&mut s, note), notes_of(&mut s, task)), (Some(task), vec![note]));
    // The end is at the edge of the task that is nearest the note, and the handle on it.
    let tip = end(&mut s, note);
    let (dx, dy) = ((tip.0 - TASK_AT.0).abs(), (tip.1 - TASK_AT.1).abs());
    assert!((dx - 0.5).abs() < 1.0e-6 && dy < 0.375 + 1.0e-6 || (dy - 0.375).abs() < 1.0e-6 && dx < 0.5 + 1.0e-6, "{tip:?}");
    let handle = run(&mut s, "shape.controls", json!({"id": note, "page": 1}))["handles"][0].clone();
    assert!(is_near((handle["x"].as_f64().unwrap(), handle["y"].as_f64().unwrap()), tip), "{handle}");
    assert_eq!(snapshot(&s).undo_steps, before.undo_steps + 1);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, before.document, "one undo takes the tie back");
    check_session(&s).unwrap();
}

#[test]
fn the_handle_dragged_to_a_bare_place_takes_the_tie_away_and_the_end_stays_there() {
    let (mut s, task, note) = tied();
    drag(&mut s, note, (1.0, 2.0));
    assert_eq!((target(&mut s, note), notes_of(&mut s, task)), (None, Vec::new()));
    assert!(is_near(end(&mut s, note), (1.0, 2.0)));
    // The end keeps its place while the words make the note higher.
    run(&mut s, "shape.set_text", json!({"id": note, "page": 1, "text": "one\ntwo\nthree\nfour\nfive"}));
    assert!(num(doc(&s), note, "Height") > 0.5, "the note is higher");
    let tip = end(&mut s, note);
    assert!(is_near(tip, (1.0, 2.0)), "{tip:?}");
    // The task goes alone then.
    run(&mut s, "shape.move", json!({"ids": [task], "page": 1, "dx": 1.0, "dy": 0.0}));
    assert_eq!(pin(&s, note), NOTE_AT);
}

#[test]
fn a_note_goes_along_with_its_task_and_one_undo_takes_both_back() {
    let (mut s, task, note) = tied();
    let (before, tip) = (snapshot(&s), end(&mut s, note));
    run(&mut s, "shape.move", json!({"ids": [task], "page": 1, "dx": -1.0, "dy": 0.0}));
    assert!(is_near(pin(&s, task), (TASK_AT.0 - 1.0, TASK_AT.1)) && is_near(pin(&s, note), (NOTE_AT.0 - 1.0, NOTE_AT.1)), "{:?}", pin(&s, note));
    let now = end(&mut s, note);
    assert!(is_near(now, (tip.0 - 1.0, tip.1)), "the end of the leader: {now:?}");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, before.document);
}

#[test]
fn a_copy_of_the_task_takes_the_note_and_a_copy_of_the_note_alone_is_tied_to_nothing() {
    let (mut s, task, note) = tied();
    assert_eq!(run(&mut s, "edit.copy", json!({"ids": [task]}))["copied"], 2, "the task and its note");
    let pasted = ids(&run(&mut s, "edit.paste", json!({}))["ids"]);
    assert_eq!(pasted.len(), 2);
    assert_eq!((target(&mut s, pasted[1]), notes_of(&mut s, pasted[0])), (Some(pasted[0]), vec![pasted[1]]));
    assert_eq!((target(&mut s, note), notes_of(&mut s, task)), (Some(task), vec![note]), "the first two keep their tie");
    run(&mut s, "edit.copy", json!({"ids": [note]}));
    let alone = ids(&run(&mut s, "edit.paste", json!({}))["ids"]);
    assert_eq!(alone.len(), 1);
    assert_eq!(target(&mut s, alone[0]), None);
    assert_eq!(notes_of(&mut s, task), [note]);
    check_session(&s).unwrap();
}

#[test]
fn a_note_goes_when_its_task_is_deleted() {
    let (mut s, task, note) = tied();
    run(&mut s, "shape.delete", json!({"ids": [task], "page": 1}));
    assert!(!is_there(&s, task) && !is_there(&s, note));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(target(&mut s, note), Some(task));
    run(&mut s, "shape.delete", json!({"ids": [note], "page": 1}));
    assert!(is_there(&s, task) && notes_of(&mut s, task).is_empty());
}

#[test]
fn a_pool_that_is_moved_takes_a_task_and_its_note_along_once() {
    let mut s = blank_session();
    let pool = id_of(&run(&mut s, "shape.drop", json!({"master": "bpmn.pool", "page": 1, "x": 5.0, "y": 4.0, "snap": false})));
    let task = drop_shape(&mut s, TASK, 6.0, 4.0);
    let note = drop_shape(&mut s, NOTE, 4.0, 4.0);
    drag(&mut s, note, (6.0, 4.0));
    assert_eq!(target(&mut s, note), Some(task));
    let (was, now) = ((pin(&s, task), pin(&s, note)), run(&mut s, "shape.move", json!({"ids": [pool], "page": 1, "dx": 0.5, "dy": 1.0})));
    for (id, was) in [(task, was.0), (note, was.1)] {
        assert!(is_near(pin(&s, id), (was.0 + 0.5, was.1 + 1.0)), "shape {id}: {was:?} and {:?}, {now}", pin(&s, id));
    }
}

#[test]
fn callout_attach_ties_a_note_as_the_drag_does() {
    let (mut dragged, _, note) = tied();
    let mut s = blank_session();
    let task = drop_shape(&mut s, TASK, TASK_AT.0, TASK_AT.1);
    assert_eq!(drop_shape(&mut s, NOTE, NOTE_AT.0, NOTE_AT.1), note);
    run(&mut s, "callout.attach", json!({"id": note, "target": task, "page": 1}));
    assert_eq!(list(&mut s, note), list(&mut dragged, note));
    assert_eq!(list(&mut s, task), list(&mut dragged, task));
    assert_eq!(user(&s, note, "Side"), user(&dragged, note, "Side"));
}

#[test]
fn a_task_has_at_most_256_notes() {
    let mut s = blank_session();
    let task = drop_shape(&mut s, TASK, TASK_AT.0, TASK_AT.1);
    let notes: Vec<u32> = (0..257_u32).map(|at| drop_shape(&mut s, NOTE, 1.0 + f64::from(at % 16) * 0.5, 7.0)).collect();
    let (last, tied) = notes.split_last().unwrap();
    for note in tied {
        run(&mut s, "callout.attach", json!({"id": note, "target": task, "page": 1}));
    }
    assert_eq!(notes_of(&mut s, task).len(), 256);
    let before = snapshot(&s);
    for (command, params) in [
        ("callout.attach", json!({"id": last, "target": task, "page": 1})),
        ("shape.move_control", json!({"id": last, "page": 1, "row": "Association", "x": TASK_AT.0, "y": TASK_AT.1})),
    ] {
        match s.execute(command, &params) {
            Err(EngineError::Failed { msg, .. }) => assert!(msg.contains("a shape has at most 256 callouts"), "{command}: {msg}"),
            other => panic!("{command}: {other:?}"),
        }
    }
    assert_eq!(snapshot(&s).document, before.document);
}

/// M12: the note is a group whose members are placed (`ObjType` 8), and a route goes round it as round any shape that stands in its way.
#[test]
fn a_route_goes_round_a_note() {
    let mut s = blank_session();
    let from = drop_shape(&mut s, TASK, 2.0, 4.0);
    let to = drop_shape(&mut s, TASK, 9.0, 4.0);
    let note = drop_shape(&mut s, NOTE, 5.5, 4.0);
    assert_eq!(num(doc(&s), note, "ObjType"), 8.0);
    let flow = id_of(&run(&mut s, "connector.add", json!({"from": {"id": from}, "to": {"id": to}, "page": 1})));
    // The task goes up and down again, so that the connector is routed with the note there.
    for dy in [0.5, -0.5] {
        run(&mut s, "shape.move", json!({"ids": [to], "page": 1, "dx": 0.0, "dy": dy}));
    }
    let path = route(doc(&s), flow);
    let crosses = |a: P, b: P| {
        let (low, high) = ((a.0.min(b.0), a.1.min(b.1)), (a.0.max(b.0), a.1.max(b.1)));
        low.0 < 6.0 - 1.0e-6 && high.0 > 5.0 + 1.0e-6 && low.1 < 4.15625 - 1.0e-6 && high.1 > 3.84375 + 1.0e-6
    };
    assert!(path.windows(2).all(|leg| !crosses(leg[0], leg[1])), "the route goes through the note: {path:?}");
}

/// The tie, the end of the leader and the handle come back from each format, and the note goes along with its task after the reopen.
#[test]
fn a_tied_note_comes_back_from_each_format() {
    let dir = Dir::new();
    for name in ["note.vsdx", "note.odg", "note.diacraft"] {
        let (mut s, task, note) = tied();
        let (tip, side) = (end(&mut s, note), user(&s, note, "Side"));
        let path = dir.path(name);
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut back = Session::isolated();
        run(&mut back, "file.open", json!({"path": path}));
        assert_eq!((target(&mut back, note), notes_of(&mut back, task)), (Some(task), vec![note]), "{name}");
        let now = end(&mut back, note);
        assert!((now.0 - tip.0).abs() < 1.0e-4 && (now.1 - tip.1).abs() < 1.0e-4, "{name}: the end is at {now:?}, and was at {tip:?}");
        assert_eq!(user(&back, note, "Side"), side, "{name}: the side of the bracket");
        let handle = run(&mut back, "shape.controls", json!({"id": note, "page": 1}))["handles"][0].clone();
        assert_eq!((handle["row"].as_str(), handle["tip"].as_str()), (Some("Association"), Some("Draw a new association")), "{name}");
        let was = pin(&back, note);
        run(&mut back, "shape.move", json!({"ids": [task], "page": 1, "dx": 0.75, "dy": 0.25}));
        assert!(is_near(pin(&back, note), (was.0 + 0.75, was.1 + 0.25)), "{name}: it goes along");
        drag(&mut back, note, (1.0, 1.0));
        assert_eq!(target(&mut back, note), None, "{name}: the handle works");
    }
}

/// A picture draws the leader, dotted, and one of a note that hides it does not.
#[test]
fn an_svg_and_a_pdf_draw_the_leader() {
    let dir = Dir::new();
    let (mut s, _, note) = tied();
    let drawn = |s: &mut Session, name: &str| {
        let path = dir.path(name);
        run(s, "file.export", json!({"path": path, "page": 1}));
        std::fs::read(&path).unwrap()
    };
    let shown = ["shown.svg", "shown.pdf"].map(|name| drawn(&mut s, name));
    run(&mut s, "sheet.set_cell", json!({"id": note, "page": 1, "cell": "User.HideLeader", "formula": "TRUE"}));
    let hidden = ["hidden.svg", "hidden.pdf"].map(|name| drawn(&mut s, name));
    let paths = |svg: &[u8]| String::from_utf8_lossy(svg).matches("<path").count();
    assert_eq!(paths(&shown[0]), paths(&hidden[0]) + 1, "the leader is one path of the picture");
    assert!(shown[1].len() > hidden[1].len(), "the PDF holds the leader: {} and {}", shown[1].len(), hidden[1].len());
}
