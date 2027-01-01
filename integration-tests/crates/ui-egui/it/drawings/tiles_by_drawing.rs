//! With two drawings side by side a recovery copy, a save, a close and a program go by the drawing and not by the tile: one test for each.

use std::path::Path;

use diacraft_engine::Session;
use diacraft_testkit::fixtures::landscape_session;
use diacraft_ui_egui::render_worker::bundled_drawer;
use diacraft_ui_egui::start_session;
use serde_json::{Value, json};

use super::side_by_side::tiles;
use super::strip::{beside, front, show, state};
use crate::files::recovery_start::{copies, copies_on_disk, let_the_interval_pass, start};
use crate::files::stencil_close::{Asked, heading, press_to_the_end, window};
use crate::support::{Rest, TempDir, Window, call, click, controlled_with, drawing_window, run_command};

fn arrange(w: &mut Window) {
    run_command(w, "window.arrangeAll", json!({}));
    assert_eq!(tiles(w).len(), 2);
}

fn drop_one(w: &mut Window) {
    run_command(w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 3.0}));
}

fn shapes(w: &Window) -> usize {
    w.state().session().document().unwrap().pages.get(0).unwrap().shapes.len()
}

/// The shapes on the first page of the drawing saved at `path`.
fn shapes_in(path: &Path) -> usize {
    let mut other = Session::new();
    other.execute("file.open", &json!({"path": path.to_str().unwrap()})).unwrap();
    other.document().unwrap().pages.get(0).unwrap().shapes.len()
}

/// The names on the strips of the two windows, from the left, with their stars.
fn unsaved(w: &Window) -> Vec<bool> {
    state(w)["drawings"]["list"].as_array().unwrap().iter().map(|drawing| drawing["unsaved"].as_bool().unwrap()).collect()
}

/// A press in the middle of the tile of the window `view`.
fn press_tile(w: &mut Window, view: u64) {
    let middle = tiles(w).into_iter().find(|(id, _)| *id == view).unwrap().1.center();
    click(w, middle);
    w.rest();
}

/// Each drawing has a copy of its own when the interval has passed, whichever tile is in front, and the next start offers both.
#[test]
fn both_drawings_have_a_recovery_copy() {
    let root = TempDir::new("tiles-recovery");
    let mut w = start(root.path());
    drop_one(&mut w);
    w.state_mut().open_beside(start_session()).unwrap();
    w.rest();
    arrange(&mut w);
    drop_one(&mut w);
    press_tile(&mut w, 1);
    drop_one(&mut w);
    let_the_interval_pass(&mut w);
    assert_eq!(copies_on_disk(root.path()), 2);
    // The program ends with no question answered.
    eframe::App::on_exit(w.state_mut());
    drop(w);
    let w = start(root.path());
    assert_eq!(copies(&w), 2);
}

/// Save writes the drawing in front and takes the star from its strip alone.
#[test]
fn a_save_is_of_the_drawing_in_front() {
    let dir = TempDir::new("tiles-save");
    let mut w = drawing_window([1200.0, 800.0]);
    drop_one(&mut w);
    beside(&mut w);
    drop_one(&mut w);
    drop_one(&mut w);
    arrange(&mut w);
    press_tile(&mut w, 1);
    run_command(&mut w, "file.save_as", json!({"path": dir.file("left.diacraft")}));
    assert_eq!((unsaved(&w), shapes_in(&dir.file("left.diacraft"))), (vec![false, true], 1));
    press_tile(&mut w, 2);
    run_command(&mut w, "file.save_as", json!({"path": dir.file("right.vsdx")}));
    assert_eq!((unsaved(&w), shapes_in(&dir.file("right.vsdx"))), (vec![false, false], 2));
}

/// The cross on the tab of a drawing behind asks about that drawing, which comes to the front in its tile. Cancel leaves both tiles, and Don't Save takes one away.
#[test]
fn a_close_asks_about_the_drawing_of_the_tile() {
    let mut w = window(None, &Asked::default());
    drop_one(&mut w);
    beside(&mut w);
    arrange(&mut w);
    let close = |w: &mut Window| {
        let cross = w.state().element("view-tab.1.close").unwrap().rect.center();
        click(w, cross);
        w.rest();
        heading(w, "Drawing1");
    };
    close(&mut w);
    press_to_the_end(&mut w, "prompt.cancel");
    assert_eq!((tiles(&w).len(), front(&w).0), (2, 1), "the drawing it asked about stays in front");
    close(&mut w);
    press_to_the_end(&mut w, "prompt.dont_save");
    assert_eq!((front(&w).0, shapes(&w), tiles(&w).len()), (2, 0, 0), "one window is left, with the whole area");
    assert_eq!(state(&w)["tiles"]["arrangement"], "tabs");
}

/// A program that works in the drawing behind changes its tile and nothing of the one in front: its page, zoom, selection, undo steps, notice and title stay.
#[test]
fn a_program_works_in_the_drawing_it_names() {
    let (mut w, tx) = controlled_with(|app| app.with_inline_pictures(bundled_drawer()));
    call(&mut w, &tx, "engine.execute", json!({"command": "file.new", "params": {}})).unwrap();
    beside(&mut w);
    drop_one(&mut w);
    arrange(&mut w);
    let seen = |w: &Window| {
        let app = w.state();
        let state = app.window_state();
        let kept = ["page", "zoomPercent", "selection", "tool", "views", "tiles", "pageRect"].map(|key| state[key].clone());
        (kept, app.session().history().unwrap().undo_len(), app.notice().map(str::to_owned), app.window_title())
    };
    let before = seen(&w);
    let made: Value = call(
        &mut w,
        &tx,
        "engine.execute",
        json!({"command": "shape.drop", "params": {"master": "rectangle", "page": 1, "x": 3.0, "y": 3.0}, "drawing": 1}),
    )
    .unwrap();
    w.rest();
    assert!(made["id"].is_u64(), "{made}");
    assert_eq!(seen(&w), before);
    show(&mut w, 1);
    assert_eq!(shapes(&w), 1);
    let picture = w.state().picture_state();
    assert!(picture["shown"]["litPixels"].as_u64().unwrap() > 0, "the tile had been painted with the new shape: {picture}");
    w.state_mut().open_beside(landscape_session()).unwrap();
    w.rest();
    assert_eq!((tiles(&w).len(), w.state().ui_panics()), (3, 0));
}
