//! A master window and a new master that took the number of a deleted one, by the window's keys and rows: after an Undo of both, Yes at
//! the window's question writes nothing, and the deleted master is renamed, opened and deleted as before.

use egui::{Key, Modifiers};
use serde_json::json;

use super::windows;
use crate::drawings::strip::{cross_rect, tab_rect};
use crate::edit::text::editing::{key, type_text};
use crate::files::saving::ctrl;
use crate::stencils::master_menu::{editing, empty_place, hit, masters, right_click, right_click_at};
use crate::support::{Rest, Window, click, run_command};

/// How many shapes the one master of the stencil `id` holds.
fn shapes_of_the_master(w: &Window, id: &str) -> usize {
    let stencil = w.state().session().document_in(&format!("stencil:{id}")).expect("the stencil");
    stencil.masters.iter().next().map_or(0, |master| master.shapes.len())
}

fn click_tab(w: &mut Window, view: u64) {
    let at = tab_rect(w, view).center();
    click(w, at);
    w.rest();
}

/// Catches Yes at the question of a new master's window writing over the master that an Undo brought back to its number, and that master
/// then not being its own for Rename, Edit Master and Delete.
#[test]
fn yes_in_the_window_of_a_master_that_is_gone_writes_nothing_over_the_one_at_its_number() {
    let (mut w, id) = editing(&["Box"]);
    hit(&mut w, "shapes.tile.Box");
    key(&mut w, Key::Delete, Modifiers::NONE);
    let place = empty_place(&w);
    right_click_at(&mut w, place);
    hit(&mut w, "shapes.galleryMenu.newMaster");
    type_text(&mut w, "Other");
    key(&mut w, Key::Enter, Modifiers::NONE);
    right_click(&mut w, "shapes.tile.Other");
    hit(&mut w, "shapes.tileMenu.editMaster");
    hit(&mut w, "shapes.editMenu.shape");
    for x in [1.0, 3.0] {
        run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": x, "y": 1.0}));
    }

    click_tab(&mut w, 1);
    key(&mut w, Key::Z, ctrl());
    key(&mut w, Key::Z, ctrl());
    assert_eq!(masters(&mut w, &id), ["Box"], "two Undos give Box back");

    click_tab(&mut w, 2);
    let cross = cross_rect(&w, 2).center();
    click(&mut w, cross);
    w.rest();
    assert!(w.state().prompt_open(), "the window has a change, so it asks");
    hit(&mut w, "prompt.save");
    w.rest();
    let said = w.state().open_error().unwrap_or_default().to_owned();
    assert!(said.contains("no longer in the drawing"), "{said:?}");
    assert_eq!((masters(&mut w, &id), shapes_of_the_master(&w, &id)), (vec!["Box".to_owned()], 1), "Box is as it was");
    assert_eq!(windows(&w).len(), 2, "the window stays");

    click_tab(&mut w, 1);
    hit(&mut w, "shapes.tile.Box");
    key(&mut w, Key::F2, Modifiers::NONE);
    type_text(&mut w, "Crate");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert_eq!(masters(&mut w, &id), ["Crate"]);
    right_click(&mut w, "shapes.tile.Crate");
    hit(&mut w, "shapes.tileMenu.editMaster");
    hit(&mut w, "shapes.editMenu.shape");
    assert_eq!(windows(&w).len(), 3, "Crate has a window of its own");
    run_command(&mut w, "master.close", json!({"update": false}));
    click_tab(&mut w, 1);
    right_click(&mut w, "shapes.tile.Crate");
    hit(&mut w, "shapes.tileMenu.deleteMaster");
    assert!(masters(&mut w, &id).is_empty());
    assert_eq!(w.state().ui_panics(), 0);
}
