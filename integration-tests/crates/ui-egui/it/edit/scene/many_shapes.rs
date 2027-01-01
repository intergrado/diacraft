//! A page of more shapes than a command once took and a scene once knew: Select All takes every shape, the commands after it take them all, and the pointer finds each, by a click, a rubber
//! band and a lasso.

use std::path::PathBuf;

use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use diacraft_ui_egui::work;
use egui::{Key, Modifiers};
use serde_json::json;

use crate::edit::text::editing::{at, click_at, drag_with, edit_window_on, key, shape_ids};
use crate::stencils::stencils::{Textures, paint, save_png};
use crate::support::large_page::{plain_middle, plain_page};
use crate::support::{Rest, Window, fast_window_with, run_command};

/// A window at 100% on a plain page of `n` shapes, and their `ID`s in the page's order.
fn window_on_plain(n: usize) -> (Window, Vec<u32>) {
    let (session, ids) = plain_page(n);
    (edit_window_on(session, [1280.0, 900.0]), ids)
}

/// Moves the view so that the point `p` of the page is in the middle of it.
fn look_at(w: &mut Window, p: (f64, f64)) {
    let (here, middle) = (at(w, p.0, p.1), w.state().canvas_middle().expect("the page has been drawn"));
    run_command(w, "view.pan", json!({"dx": middle.x - here.x, "dy": middle.y - here.y}));
}

fn select_all_delete_and_undo(n: usize) {
    let (mut w, ids) = window_on_plain(n);
    key(&mut w, Key::A, Modifiers::COMMAND);
    assert_eq!(w.state().selection().len(), n, "Select All takes every shape of the page");
    assert!(w.state().selection().iter().eq(ids.iter().rev()), "from the front to the back");
    assert_eq!(w.state().notice(), None, "and leaves none out to be said");
    key(&mut w, Key::Delete, Modifiers::NONE);
    assert_eq!(shape_ids(&w), Vec::<u32>::new(), "Delete takes every one");
    key(&mut w, Key::Z, Modifiers::COMMAND);
    assert_eq!(shape_ids(&w), ids, "and one Undo brings them all back");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn select_all_then_delete_on_5001_shapes_takes_every_one() {
    select_all_delete_and_undo(5_001);
}

#[test]
fn select_all_then_delete_on_20001_shapes_takes_every_one() {
    select_all_delete_and_undo(20_001);
}

#[test]
fn a_click_finds_the_last_of_20001_shapes() {
    let (mut w, ids) = window_on_plain(20_001);
    let p = plain_middle(20_000, 20_001);
    look_at(&mut w, p);
    click_at(&mut w, p.0, p.1);
    assert_eq!(w.state().selection(), [ids[20_000]]);
    assert_eq!(w.state().notice(), None, "the pointer reaches every shape of the page");
}

#[test]
fn a_rubber_band_and_a_lasso_take_the_last_of_20002_shapes() {
    // The last two shapes make the last row, 200 to a row, so a net round them holds them alone.
    let (mut w, ids) = window_on_plain(20_002);
    let (from, to) = (plain_middle(20_000, 20_002), plain_middle(20_001, 20_002));
    look_at(&mut w, from);
    drag_with(&mut w, (from.0 - 0.7, from.1 + 0.6), (to.0 + 0.7, to.1 - 0.6), Modifiers::NONE);
    assert_eq!(w.state().selection(), &ids[20_000..]);
    w.state_mut().select(&[]);
    let (x, y) = to;
    run_command(
        &mut w,
        "edit.selectRegion",
        json!({"polygon": [[x - 0.7, y - 0.6], [x + 0.7, y - 0.6], [x + 0.7, y + 0.6], [x - 0.7, y + 0.6], [x - 0.8, y]]}),
    );
    assert_eq!(w.state().selection(), [ids[20_001]]);
}

/// A selection of 50,000 shapes is drawn by its frame and by no more frames of single shapes than a thousand: a frame of the window at rest reads no shape for it, the first one reads only
/// those at the edges of the selection, and neither looks every selected shape up to tell whether a button is live.
#[test]
fn a_selection_of_50000_shapes_is_drawn_without_a_frame_for_each_or_a_read_of_every_one() {
    let n = 50_000;
    let (mut w, _) = window_on_plain(n);
    w.state_mut().execute("edit.selectAll", &json!({})).unwrap();
    work::reset();
    w.step();
    let first = work::work();
    assert!(first.selection_marks <= 1_000, "{} frames painted", first.selection_marks);
    assert!(first.frame_takes <= 5_000, "{} shapes taken for the frame round {n}", first.frame_takes);
    assert!(first.scene_lookups <= 10_000, "{} shapes looked up for the first frame with {n} selected", first.scene_lookups);
    assert_eq!(first.ribbon_queries, 0, "no tab of the ribbon asks the engine about the shapes selected, or reads the page again");
    w.rest();
    work::reset();
    w.step();
    let rest = work::work();
    assert!(rest.selection_marks <= 1_000, "{} frames painted at rest", rest.selection_marks);
    assert_eq!(rest.frame_takes, 0, "a frame at rest reads nothing for the frame round the selection");
    assert!(rest.scene_lookups <= 2_000, "{} shapes looked up for a frame at rest", rest.scene_lookups);
    let summary = w.state().selection_summary().unwrap_or_default();
    assert!(summary.ends_with("shapes selected"), "{summary}");
    assert_eq!(summary.chars().filter(char::is_ascii_digit).collect::<String>(), n.to_string());
}

/// Pictures of a selection of 50,000 shapes, light and dark, for a person to look at.
#[test]
#[ignore = "writes pictures of a large selection to MANY_SHOTS, for a person to look at"]
fn a_look_at_a_selection_of_50000_shapes() {
    let dir = PathBuf::from(std::env::var_os("MANY_SHOTS").expect("MANY_SHOTS names the folder to write to"));
    std::fs::create_dir_all(&dir).unwrap();
    let textures = Textures::default();
    let (session, _) = plain_page(50_000);
    let app = DiacraftApp::new(session, None).with_view_drawers(bundled_drawer, true);
    let mut w = fast_window_with(app, [1400.0, 900.0], textures.clone());
    w.rest();
    run_command(&mut w, "view.zoom", json!({"percent": 50}));
    run_command(&mut w, "edit.selectAll", json!({}));
    for view in ["", "-page"] {
        if view == "-page" {
            run_command(&mut w, "view.fitPage", json!({}));
        }
        for theme in ["light", "dark"] {
            run_command(&mut w, "window.theme", json!({"theme": theme}));
            save_png(&dir.join(format!("select-all-50000{view}-{theme}.png")), paint(&w, &textures));
        }
    }
}
