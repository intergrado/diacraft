//! The group Currently active of the Snap & Glue dialog: Snap, Glue, Dynamic grid and Drawing aids. What is checked is the document and the person's setting.

use egui::accesskit::Toggled;
use egui_kittest::kittest::{NodeT, Queryable};
use serde_json::{Value, json};

use crate::edit::text::editing::edit_window;
use crate::support::{Rest, Window, press, run_command};

fn open(w: &mut Window) {
    run_command(w, "window.snapGlue", json!({"tab": "General"}));
    w.rest();
}

/// A press on the dialog's box for `option`.
fn tick(w: &mut Window, option: &str) {
    press(w, &format!("snapglue.option.{option}"));
    w.rest();
}

fn close(w: &mut Window, button: &str) {
    press(w, &format!("snapglue.{button}"));
    w.rest();
}

fn settings(w: &mut Window) -> Value {
    w.state_mut().execute("snap.settings", &json!({})).unwrap()
}

/// Whether the box labelled `label` is ticked, as a screen reader hears it.
fn ticked(w: &Window, label: &str) -> bool {
    w.get_by_label(label).accesskit_node().toggled() == Some(Toggled::True)
}

/// Whether the dialog's box for `option` takes a press.
fn works(w: &Window, option: &str) -> bool {
    w.state().element(&format!("snapglue.option.{option}")).unwrap_or_else(|| panic!("{option} is not drawn")).enabled
}

fn drawing_aids(w: &Window) -> Value {
    w.state().window_state()["drawingAids"].clone()
}

#[test]
fn general_has_the_four_boxes_of_currently_active_in_order_all_ticked() {
    let mut w = edit_window([1280.0, 900.0]);
    open(&mut w);
    let top = |w: &Window, option: &str| w.state().element(&format!("snapglue.option.{option}")).unwrap_or_else(|| panic!("{option}")).rect.top();
    let tops = ["snap", "glue", "dynamic_grid", "drawing_aids", "ruler"].map(|option| top(&w, option));
    assert!(tops.windows(2).all(|pair| pair[0] < pair[1]), "in order, above the two columns: {tops:?}");
    assert_eq!(top(&w, "ruler"), top(&w, "glue_guides"), "the two columns start together");
    assert!(ticked(&w, "Dynamic grid") && ticked(&w, "Drawing aids"), "on for a new person");
    for option in ["snap", "glue", "dynamic_grid"] {
        assert_eq!(w.state().snap_dialog_shows(option), Some(true), "{option}");
    }
    for option in ["snap", "glue", "dynamic_grid", "drawing_aids", "grid", "glue_guides"] {
        assert!(works(&w, option), "{option} takes a press");
    }
}

/// Drawing aids is kept with the person and sends nothing to the drawing; Dynamic grid is the drawing's, the ribbon box's setting.
#[test]
fn ok_keeps_drawing_aids_with_the_person_and_dynamic_grid_with_the_drawing() {
    let mut w = edit_window([1280.0, 900.0]);
    let revision = w.state().session().revision();
    open(&mut w);
    tick(&mut w, "drawing_aids");
    assert_eq!(drawing_aids(&w), json!(true), "nothing is sent before OK");
    close(&mut w, "cancel");
    assert_eq!(drawing_aids(&w), json!(true), "Cancel leaves it");
    open(&mut w);
    tick(&mut w, "drawing_aids");
    close(&mut w, "ok");
    assert_eq!(drawing_aids(&w), json!(false));
    assert_eq!(w.state().session().revision(), revision, "the drawing is as it was");
    open(&mut w);
    assert!(!ticked(&w, "Drawing aids"), "the box shows the person's setting");
    let entries = w.state().session().journal().len();
    tick(&mut w, "dynamic_grid");
    tick(&mut w, "drawing_aids");
    close(&mut w, "ok");
    assert_eq!(drawing_aids(&w), json!(true));
    assert_eq!(settings(&mut w)["dynamic_grid"], json!(false));
    let journal = w.state().session().journal();
    assert_eq!(journal.len(), entries + 1);
    assert_eq!(journal.last(), Some(&("snap.set".to_owned(), json!({"dynamic_grid": false}))));
}

#[test]
fn with_snap_clear_the_two_boxes_and_snap_to_are_gray_and_keep_their_ticks() {
    let mut w = edit_window([1280.0, 900.0]);
    open(&mut w);
    tick(&mut w, "snap");
    for option in ["dynamic_grid", "drawing_aids", "ruler", "grid", "guides", "snap_extensions", "intersections"] {
        assert!(!works(&w, option), "{option} is gray");
    }
    for option in ["snap", "glue", "glue_guides", "glue_connection_points"] {
        assert!(works(&w, option), "{option} still works");
    }
    assert!(ticked(&w, "Dynamic grid") && ticked(&w, "Drawing aids") && ticked(&w, "Snap to grid"), "the ticks are kept");
    tick(&mut w, "drawing_aids");
    tick(&mut w, "grid");
    assert!(ticked(&w, "Drawing aids") && ticked(&w, "Snap to grid"), "a gray box takes no press");
    close(&mut w, "ok");
    assert_eq!(drawing_aids(&w), json!(true));
    assert_eq!(settings(&mut w)["grid"], json!(true));
    open(&mut w);
    assert!(!works(&w, "drawing_aids") && !works(&w, "grid"), "gray again when the dialog opens with Snap off");
    tick(&mut w, "snap");
    assert!(works(&w, "drawing_aids") && works(&w, "grid") && ticked(&w, "Drawing aids"));
    run_command(&mut w, "window.snapGlue", json!({"close": true}));
}

/// With Glue clear the five boxes of Glue to are gray and keep their ticks, as Snap to's are with Snap clear; Snap to stays live. With both clear both columns are gray.
#[test]
fn with_glue_clear_glue_to_is_gray_and_snap_to_stays_live() {
    let mut w = edit_window([1280.0, 900.0]);
    open(&mut w);
    let glue_to = ["glue_guides", "glue_handles", "glue_vertices", "glue_connection_points", "glue_geometry"];
    let ticks = |w: &Window| glue_to.map(|option| w.state().snap_dialog_shows(option));
    let before = ticks(&w);
    tick(&mut w, "glue");
    for option in glue_to {
        assert!(!works(&w, option), "{option} is gray");
    }
    for option in ["snap", "glue", "ruler", "grid", "snap_connection_points", "dynamic_grid", "drawing_aids"] {
        assert!(works(&w, option), "{option} still works");
    }
    tick(&mut w, "glue_guides");
    assert_eq!(ticks(&w), before, "a gray box takes no press, and the ticks are kept");
    close(&mut w, "ok");
    assert_eq!(settings(&mut w)["glue_guides"], json!(true));
    open(&mut w);
    assert!(!works(&w, "glue_guides"), "gray again when the dialog opens with Glue off");
    tick(&mut w, "snap");
    assert!(!works(&w, "glue_guides") && !works(&w, "grid"), "both columns gray with both clear");
    tick(&mut w, "snap");
    tick(&mut w, "glue");
    assert!(glue_to.iter().all(|option| works(&w, option)), "live once Glue is ticked again");
}
