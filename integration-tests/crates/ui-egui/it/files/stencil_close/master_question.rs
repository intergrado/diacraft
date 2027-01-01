//! The question of a master's window that closes with changes: Yes updates the master and the shapes that use it, No drops the changes, and Cancel keeps the window.

use egui_kittest::kittest::Queryable;

use super::*;
use crate::drawings::master_window::{a_box, edit};
use crate::drawings::strip::{beside, cross_rect, front, tab_ids};
use crate::drawings::tabs_by_hand::menu_row;

/// What the button No does, under the question.
const DETAIL: &str = "No closes the window and drops its changes.";

/// A saved drawing with two shapes of the master Box, whose window is in front with another fill for its shape. → the master's `ID`.
fn a_box_filled_anew(w: &mut Window, dir: &TempDir) -> u32 {
    let master = a_box(w);
    run_command(w, "shape.drop", json!({"master": master, "stencil": "document", "page": 1, "x": 6.0, "y": 3.0}));
    run_command(w, "file.save_as", json!({"path": dir.file("plan.diacraft")}));
    edit(w, master);
    fill(w, "#00FF00");
    master
}

fn fill(w: &mut Window, colour: &str) {
    let shape = w.state().session().document().unwrap().pages.get(0).unwrap().shapes.iter().next().unwrap().id;
    run_command(w, "shape.format", json!({"ids": [shape], "page": 1, "fill": colour}));
}

/// The fill of each shape of the first page of the drawing in front.
fn fills(w: &mut Window) -> Vec<String> {
    let ids: Vec<u32> = w.state().session().drawing_document().unwrap().pages.get(0).unwrap().shapes.iter().map(|shape| shape.id).collect();
    let of = |w: &mut Window, id: u32| {
        let params = json!({"document": "drawing", "command": "sheet.cell", "params": {"id": id, "page": 1, "cell": "FillForegnd"}});
        let answer = w.state_mut().execute("document.run", &params).unwrap();
        answer["result"]["shown"].as_str().unwrap_or_else(|| panic!("no value in {answer}")).to_owned()
    };
    ids.into_iter().map(|id| of(w, id)).collect()
}

fn press_the_cross(w: &mut Window, view: u64) {
    let cross = cross_rect(w, view).center();
    click(w, cross);
    w.rest();
}

#[test]
fn yes_at_the_cross_updates_the_master_and_every_shape_that_uses_it() {
    let dir = TempDir::new("master-question-yes");
    let mut w = window(None, &Asked::default());
    a_box_filled_anew(&mut w, &dir);
    let before = fills(&mut w);
    press_the_cross(&mut w, 2);
    w.get_by_label("Update Box and the shapes that use it?");
    w.get_by_label(DETAIL);
    let buttons: Vec<bool> =
        ["Yes", "No", "Cancel"].iter().map(|label| w.query_by_role_and_label(egui::accesskit::Role::Button, label).is_some()).collect();
    assert_eq!(buttons, [true; 3]);
    let lefts = ["prompt.save", "prompt.dont_save", "prompt.cancel"].map(|name| w.state().element(name).unwrap().rect.left());
    assert!(lefts[0] < lefts[1] && lefts[1] < lefts[2], "in this order: {lefts:?}");
    press_to_the_end(&mut w, "prompt.save");
    assert_eq!((document_ids(&mut w), tab_ids(&w)), (vec!["drawing".to_owned()], Vec::new()));
    let after = fills(&mut w);
    assert!(after.len() == 2 && after.iter().zip(&before).all(|(now, was)| now != was), "both shapes follow: {before:?} {after:?}");
    assert!(w.state().session().is_dirty(), "the drawing has the change now");
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(fills(&mut w), before, "in one step");
}

#[test]
fn no_at_the_cross_changes_nothing_and_cancel_keeps_the_window() {
    let dir = TempDir::new("master-question-no");
    let mut w = window(None, &Asked::default());
    a_box_filled_anew(&mut w, &dir);
    let before = fills(&mut w);
    press_the_cross(&mut w, 2);
    press_to_the_end(&mut w, "prompt.cancel");
    assert!(!w.state().prompt_open());
    assert_eq!((document_ids(&mut w), front(&w).1), (vec!["drawing".to_owned(), "master:1".to_owned()], 2));
    assert!(w.state().session().is_dirty(), "with its change");

    // The key asks as the cross does, and Escape is Cancel.
    key(&mut w, egui::Key::F4, ctrl());
    master_heading(&w, "Box (Document Stencil)");
    key(&mut w, egui::Key::Escape, egui::Modifiers::NONE);
    assert_eq!(document_ids(&mut w).len(), 2);

    press_the_cross(&mut w, 2);
    press_to_the_end(&mut w, "prompt.dont_save");
    assert_eq!((document_ids(&mut w), fills(&mut w)), (vec!["drawing".to_owned()], before));
    assert!(!w.state().session().is_dirty(), "the drawing is as its file is");
}

/// The window of a master of a drawing behind: the drawing comes to the front for the question.
#[test]
fn the_cross_of_a_master_of_a_drawing_behind_asks_over_its_drawing() {
    let dir = TempDir::new("master-question-behind");
    let mut w = window(None, &Asked::default());
    a_box_filled_anew(&mut w, &dir);
    beside(&mut w);
    assert_eq!(front(&w), (2, 3));
    press_the_cross(&mut w, 2);
    master_heading(&w, "Box (Document Stencil)");
    assert_eq!(front(&w).0, 1);
    press_to_the_end(&mut w, "prompt.dont_save");
    assert_eq!(document_ids(&mut w), ["drawing"]);
    assert_eq!(tab_ids(&w), [1, 3]);
}

/// The program closes over a changed drawing, the changed window of a master in front and a stencil with changes: they are asked about in this order, and Cancel at any of them keeps all three.
#[test]
fn a_close_of_the_program_asks_about_the_master_the_drawing_and_the_stencil() {
    let dir = TempDir::new("master-question-three");
    let mut w = window(None, &Asked::default());
    a_box_filled_anew(&mut w, &dir);
    run_command(&mut w, "document.activate", json!({"document": "drawing"}));
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 2.0, "y": 6.0}));
    let stencil = unsaved_stencil(&mut w);
    run_command(&mut w, "document.activate", json!({"document": "master:1"}));
    for refused_at in 0..3 {
        ask_to_close(&mut w);
        for question in 0..=refused_at {
            match question {
                0 => master_heading(&w, "Box (Document Stencil)"),
                1 => heading(&w, "plan.diacraft"),
                _ => heading(&w, "Stencil1"),
            }
            let button = if question == refused_at { "prompt.cancel" } else { "prompt.dont_save" };
            assert!(!closes(&press_to_the_end(&mut w, button)), "question {question} of {refused_at}");
        }
        assert!(!w.state().prompt_open());
        assert!(document_ids(&mut w).contains(&"master:1".to_owned()) && stencil_unsaved(&mut w, &stencil), "{refused_at}");
        assert!(w.state().session().drawing_is_dirty());
    }
}

/// An Undo in the drawing takes the master away while its window is open: the window stays, Yes says why it cannot update, and No closes it.
#[test]
fn a_master_that_is_gone_is_closed_by_no_and_yes_says_why_not() {
    let mut w = window(None, &Asked::default());
    let (master, _) = new_master(&mut w, None);
    run_command(&mut w, "master.edit", json!({"master": master}));
    draw_a_box(&mut w);
    run_command(&mut w, "document.activate", json!({"document": "drawing"}));
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(tab_ids(&w), [1, 2], "the window of the master that is gone stays");
    press_the_cross(&mut w, 2);
    press_to_the_end(&mut w, "prompt.save");
    let said = w.state().open_error().expect("the refusal is said").to_owned();
    assert!(said.contains("master"), "{said}");
    assert_eq!(tab_ids(&w), [1, 2]);
    press_the_cross(&mut w, 2);
    press_to_the_end(&mut w, "prompt.dont_save");
    assert_eq!((document_ids(&mut w), w.state().ui_panics()), (vec!["drawing".to_owned()], 0));
}

/// A program closes the window that a question is about: the question goes with it, and nothing is sent for it.
#[test]
fn a_question_goes_with_the_window_it_is_about() {
    let dir = TempDir::new("master-question-gone");
    let mut w = window(None, &Asked::default());
    a_box_filled_anew(&mut w, &dir);
    press_the_cross(&mut w, 2);
    assert!(w.state().prompt_open());
    run_command(&mut w, "master.close", json!({"document": "master:1", "update": false}));
    assert!(!w.state().prompt_open());
    assert_eq!((document_ids(&mut w), w.state().session().is_dirty()), (vec!["drawing".to_owned()], false));
}

/// Close Others at the tab of a master closes the other masters, each after its question, and leaves the drawing's window, which the master stands on. At the drawing's tab every master closes.
#[test]
fn close_others_asks_about_each_master() {
    let dir = TempDir::new("master-close-others");
    let mut w = window(None, &Asked::default());
    a_box_filled_anew(&mut w, &dir);
    run_command(&mut w, "document.activate", json!({"document": "drawing"}));
    let (ring, _) = new_master(&mut w, None);
    run_command(&mut w, "master.edit", json!({"master": ring}));
    draw_a_box(&mut w);
    menu_row(&mut w, 3, "Close Others");
    master_heading(&w, "Box (Document Stencil)");
    press_to_the_end(&mut w, "prompt.dont_save");
    assert_eq!((tab_ids(&w), front(&w).1), (vec![1, 3], 3));
    menu_row(&mut w, 1, "Close Others");
    assert!(w.state().prompt_open());
    press_to_the_end(&mut w, "prompt.dont_save");
    assert_eq!((document_ids(&mut w), tab_ids(&w)), (vec!["drawing".to_owned()], Vec::new()));
}
