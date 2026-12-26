//! A save with several drawings open: it stands over its own drawing alone, and ends in that drawing wherever it is then.

use std::path::PathBuf;

use diacraft_testkit::fixtures::landscape_session;
use egui::{Key, Modifiers};
use egui_kittest::kittest::Queryable;
use serde_json::json;

use super::{CARD, Held, REFUSED, drop_at, shapes_in, steps};
use crate::drawings::opening::{drawings, titles};
use crate::drawings::strip::{cross_rect, front, tab_rect};
use crate::edit::text::editing::{key_without_waiting, shape_ids};
use crate::files::saving::ctrl;
use crate::support::{Rest, click, press, run_command, send};
use std::time::Duration;

/// [`Held`] with a second drawing beside the first, which is in front: the window of the first is 1, and that of the second 2. The second has three shapes, and the file given back, which holds one.
fn two(what: &str) -> (Held, PathBuf) {
    let mut held = Held::new(what);
    held.w.state_mut().open_beside(landscape_session()).unwrap();
    held.w.rest();
    let file = held.dir.file("in").join("other.diacraft");
    drop_at(&mut held.w, 3.0);
    run_command(&mut held.w, "file.save_as", json!({"path": file}));
    drop_at(&mut held.w, 5.0);
    drop_at(&mut held.w, 7.0);
    show(&mut held, 1);
    assert_eq!(drawings(&held.w), [("plan.diacraft".to_owned(), true), ("other.diacraft".to_owned(), true)]);
    (held, file)
}

/// A click on the tab of the window `view`.
fn show(held: &mut Held, view: u64) {
    let tab = tab_rect(&held.w, view).center();
    click(&mut held.w, tab);
    steps(&mut held.w, 3);
    assert_eq!(front(&held.w).1, view, "the window {view} is in front: {:?}", held.w.state().notice());
}

#[test]
fn another_tab_is_worked_in_while_a_save_runs() {
    let (mut held, other) = two("save-tabs");
    held.save();
    held.w.advance(Duration::from_secs(1));
    steps(&mut held.w, 3);
    assert!(held.w.query_by_label(CARD).is_some());
    show(&mut held, 2);
    assert!(held.w.query_by_label(CARD).is_none(), "the card stands over its own drawing");
    let last = shape_ids(&held.w)[2];
    held.w.state_mut().select(&[last]);
    key_without_waiting(&mut held.w, Key::Delete, Modifiers::NONE);
    assert_eq!(shape_ids(&held.w).len(), 2, "the other drawing takes changes");
    // The keys step through the windows as ever, to the drawing that is saved and away from it.
    for view in [1, 2] {
        key_without_waiting(&mut held.w, Key::F6, ctrl());
        steps(&mut held.w, 3);
        assert_eq!(front(&held.w).1, view);
        assert_eq!(held.w.query_by_label(CARD).is_some(), view == 1);
    }
    let refused = super::call(&mut held.w, &held.tx, "engine.execute", json!({"command": "page.add", "drawing": 1})).unwrap_err();
    assert!(refused.contains(REFUSED), "a program changes the drawing that is saved in no other way: {refused}");

    held.let_go();
    assert_eq!(front(&held.w).1, 2, "the end of the save brings nothing to the front");
    assert_eq!(held.w.state().notice(), Some("Saved plan.diacraft."), "and is said all the same");
    assert_eq!(drawings(&held.w), [("plan.diacraft".to_owned(), false), ("other.diacraft".to_owned(), true)]);
    assert_eq!((shapes_in(&held.file), shapes_in(&other), shape_ids(&held.w).len()), (2, 1, 2));
    // What the save left is with its own drawing.
    show(&mut held, 1);
    assert_eq!((held.w.state().session().path(), held.w.state().is_dirty()), (Some(held.file.as_path()), false));
}

#[test]
fn a_tab_closed_while_its_save_runs_closes_when_it_has_ended() {
    for from_behind in [false, true] {
        let (mut held, _) = two("save-tab-closed");
        held.save();
        if from_behind {
            show(&mut held, 2);
        }
        let refused = super::call(
            &mut held.w,
            &held.tx,
            "engine.execute",
            json!({"command": "window.closeDrawing", "params": {"drawing": 1, "discard": true}}),
        );
        assert!(refused.unwrap_err().contains(REFUSED), "a program is told so");
        let cross = cross_rect(&held.w, 1).center();
        click(&mut held.w, cross);
        steps(&mut held.w, 3);
        assert_eq!(titles(&held.w).len(), 2, "the drawing stays until the file is written");
        assert!(!held.w.state().prompt_open(), "and nothing is asked");
        held.let_go();
        assert_eq!(drawings(&held.w), [("other.diacraft".to_owned(), true)]);
        assert_eq!(shapes_in(&held.file), 2);
        assert!(!held.w.state().prompt_open() && held.w.state().open_error().is_none());
    }
}

#[test]
fn two_drawings_are_saved_one_after_the_other() {
    let (mut held, other) = two("save-two");
    held.save();
    show(&mut held, 2);
    held.save();
    assert_eq!(held.inspect()["saving"].as_array().unwrap().len(), 2);
    held.let_go();
    assert_eq!(drawings(&held.w), [("plan.diacraft".to_owned(), false), ("other.diacraft".to_owned(), false)]);
    assert_eq!((shapes_in(&held.file), shapes_in(&other)), (2, 3), "each file holds its own drawing");
}

/// The question about the file of a drawing that is not on view waits until it is.
#[test]
fn a_save_refused_behind_is_asked_about_when_its_drawing_is_shown() {
    let (mut held, _) = two("save-behind-changed");
    held.save();
    show(&mut held, 2);
    std::fs::write(&held.file, b"something else").unwrap();
    held.let_go();
    assert!(!held.w.state().changed_prompt_open(), "nothing is asked over the other drawing");
    assert_eq!(held.w.state().notice(), Some("plan.diacraft was not saved. Show its drawing to see why."));
    show(&mut held, 1);
    assert!(held.w.state().changed_prompt_open());
    press(&mut held.w, "changed.overwrite");
    held.let_go();
    assert_eq!(drawings(&held.w), [("plan.diacraft".to_owned(), false), ("other.diacraft".to_owned(), true)]);
    assert_eq!(shapes_in(&held.file), 2);
}

/// A program saves a drawing that is not in front, and is answered when that save has ended.
#[test]
fn a_program_saves_a_drawing_behind() {
    let (mut held, other) = two("save-behind-program");
    let answer = send(&held.tx, "engine.execute", json!({"command": "file.save", "drawing": 2}));
    steps(&mut held.w, 3);
    assert!(held.w.state().saving_now() && answer.try_recv().is_err());
    drop_at(&mut held.w, 8.0);
    assert_eq!(shape_ids(&held.w).len(), 3, "the drawing in front takes changes");
    held.let_go();
    assert_eq!(answer.try_recv().unwrap().unwrap()["dirty"], false, "with the answer of the command");
    assert_eq!(drawings(&held.w), [("plan.diacraft".to_owned(), true), ("other.diacraft".to_owned(), false)]);
    assert_eq!(shapes_in(&other), 3);
}
