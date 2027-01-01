use std::sync::Arc;

use diacraft_doc::{Document, Master};
use serde_json::json;

use super::*;
use crate::session::held::held_bytes_with_stand_ins;
use crate::session::let_go::LetGo;
use crate::session::{SideKind, SideSpec};

/// A drawing and a stencil open for editing, `file-1`, with the masters M0 to M299, so that a rename copies a part of the list.
fn session_with_a_stencil() -> (Session, DocId) {
    let mut s = Session::isolated();
    s.execute("file.new", &json!({})).unwrap();
    let mut doc = Document::new_blank();
    for n in 0..300u32 {
        let name: Arc<str> = Arc::from(format!("M{n}"));
        doc.add_master(Master { id: n + 1, name: Some(Arc::clone(&name)), name_u: Some(name), ..Master::default() }).unwrap();
    }
    let kind = SideKind::Stencil { id: "file-1".to_owned() };
    let id = s.add_side("test", SideSpec { kind, title: "Stencil1".to_owned(), state: State::fresh(Arc::new(doc)) }).unwrap();
    (s, id)
}

fn rename(s: &mut Session, at: u32, name: &str) {
    s.execute("master.rename", &json!({"stencil": "file-1", "master": at.to_string(), "name": name})).unwrap();
}

fn draw(s: &mut Session) {
    s.execute("shape.draw", &json!({"page": 1, "tool": "rectangle", "points": [[2, 2], [4, 3]]})).unwrap();
}

/// What the document `id` counts, and what it holds by a walk of all its documents.
fn counted_and_exact(s: &Session, id: &DocId) -> (u64, u64) {
    let state = s.state_of(id).unwrap();
    let steps = state.history.undo_documents().chain(state.history.redo_documents());
    let docs = std::iter::once(&state.doc).chain([&state.clean]).chain(steps).map(|doc| &**doc);
    (state.held.bytes, held_bytes_with_stand_ins(docs))
}

/// The steps of a stencil that go with the drawing's are taken from the stencil's count, and the session tells the process so. It is one master that is renamed, so that each version of it but the
/// first, which the saved stencil is, and the last is held by a step alone. Catches a count that grows with each redo that is ended.
#[test]
fn what_a_stencil_lets_go_of_with_the_drawings_steps_is_taken_from_its_count() {
    let (mut s, id) = session_with_a_stencil();
    let first = counted_and_exact(&s, &id);
    assert_eq!(first.0, first.1);
    for n in 0..6 {
        rename(&mut s, 1, &format!("Other {n}"));
    }
    let full = counted_and_exact(&s, &id);
    assert_eq!(full.0, full.1, "six steps");
    s.execute("edit.undo", &json!({"steps": 3})).unwrap();
    draw(&mut s);
    let (counted, exact) = counted_and_exact(&s, &id);
    assert_eq!(counted, exact, "the three redo steps are gone");
    assert!(counted < full.0, "and freed: {counted} of {}", full.0);
    assert_eq!(s.state_of(&id).unwrap().history.redo_len(), 0);
    s.set_max_undos(2);
    let (after, exact) = counted_and_exact(&s, &id);
    assert_eq!(after, exact, "two of the three undo steps are gone");
    assert!(after < counted);
    let hold = s.published_held();
    assert_eq!(hold, s.model_held().unwrap() + after, "the session holds both");
}

/// The marks cost the drawing nothing. Catches a mark whose document is counted, or whose end frees what the drawing still holds.
#[test]
fn a_mark_adds_nothing_to_the_drawings_count_and_takes_nothing_with_it() {
    let (mut s, id) = session_with_a_stencil();
    draw(&mut s);
    let before = s.model_held();
    rename(&mut s, 1, "One");
    rename(&mut s, 51, "Two");
    assert_eq!((s.model_held(), s.model_held_exact()), (before, before));
    draw(&mut s);
    rename(&mut s, 101, "Three");
    s.side_take("test", &id).unwrap();
    assert_eq!(s.history().unwrap().undo_len(), 2, "the marks are gone");
    assert_eq!(s.model_held(), s.model_held_exact());
}

/// A run in a stencil that makes no step makes none of the drawing, and one that makes several makes as many. Catches one mark for a run, whatever it did.
#[test]
fn a_run_in_a_stencil_makes_as_many_steps_of_the_drawing_as_it_made_there() {
    let (mut s, id) = session_with_a_stencil();
    s.in_document("test", &id, |s| s.edit_if("Nothing", |_| Ok(((), false)))).unwrap();
    assert_eq!(s.history().unwrap().undo_len(), 0);
    let twice = |s: &mut Session| {
        for (step, title) in [("First", "One"), ("Second", "Two")] {
            s.edit(step, |doc| {
                doc.title = Arc::from(title);
                Ok(())
            })?;
        }
        Ok(())
    };
    s.in_document("test", &id, twice).unwrap();
    assert_eq!(s.history().unwrap().undo_labels().collect::<Vec<_>>(), ["Second", "First"]);
    s.in_document_unmarked("test", &id, twice).unwrap();
    assert_eq!(s.history().unwrap().undo_len(), 2);
    assert_eq!(s.state_of(&id).unwrap().history.undo_len(), 2, "what is not marked is not kept");
}

/// Steps that a save lets go of to make room go from both lists. Catches a stencil that keeps the memory the save asked for, and a drawing whose Undo finds no step in the stencil.
#[test]
fn what_a_save_lets_go_of_goes_from_both_lists() {
    for in_the_stencil in [false, true] {
        let (mut s, id) = session_with_a_stencil();
        draw(&mut s);
        rename(&mut s, 1, "One");
        rename(&mut s, 2, "Two");
        s.execute("edit.undo", &json!({})).unwrap();
        if in_the_stencil {
            let letting_go = |s: &mut Session| {
                s.let_go(LetGo::Steps);
                Ok(())
            };
            s.in_document("test", &id, letting_go).unwrap();
        } else {
            s.let_go(LetGo::Steps);
        }
        let of_stencil = &s.state_of(&id).unwrap().history;
        assert_eq!((of_stencil.undo_len(), of_stencil.redo_len()), (0, 0));
        assert_eq!(s.history().unwrap().undo_len(), usize::from(in_the_stencil), "the drawing's own step is not the stencil's to take");
        assert_eq!(s.history().unwrap().redo_len(), 0);
        assert_eq!(s.execute("edit.undo", &json!({})).is_ok(), in_the_stencil);
    }
}
