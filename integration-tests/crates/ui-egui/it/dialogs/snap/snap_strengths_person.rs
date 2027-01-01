//! The six snap strengths are the person's: they hold in every drawing, the dialog keeps them with the person's settings, and a
//! program's `snap.set` changes them for the session alone. What is checked is what `snap.settings` answers, what the settings file holds and where a drag
//! lands.

use std::sync::Arc;

use eframe::App as _;
use serde_json::{Value, json};

use diacraft_ui_egui::prefs_host::{LocaleSource, MemoryHost, Profile, WindowPrefs};

use crate::edit::guides::guides::near;
use crate::edit::text::editing::{drag_tile_to, edit_window, edit_window_with, frame_of, shape_ids};
use crate::support::{Rest, Window, call, controlled_with, press, run_command};

const SIZE: [f32; 2] = [1280.0, 900.0];

/// A window on the person's settings of `host`.
fn window_on(host: &Arc<MemoryHost>) -> Window {
    edit_window_with(SIZE, |app| app.with_prefs(Profile::<WindowPrefs>::open_host(host.clone(), LocaleSource::Fixed(None)).0))
}

/// The settings file of `host` once the window has closed, which saves what waits.
fn saved_text(host: &Arc<MemoryHost>, w: &mut Window) -> String {
    w.state_mut().on_exit();
    host.config_text().unwrap_or_default()
}

fn grid_strength(w: &mut Window) -> Value {
    w.state_mut().execute("snap.settings", &json!({})).unwrap()["strength_grid"].clone()
}

/// Types `pixels` in the Grid strength box of the Advanced tab and presses `button` (`ok` or `cancel`).
fn set_grid_strength(w: &mut Window, pixels: &str, button: &str) {
    run_command(w, "window.snapGlue", json!({"tab": "Advanced"}));
    press(w, "snapglue.strength.grid.box");
    crate::edit::text::editing::key(w, egui::Key::A, egui::Modifiers::COMMAND);
    crate::edit::text::editing::type_text(w, pixels);
    press(w, &format!("snapglue.{button}"));
    w.rest();
}

/// What the box of the dialog says it starts from; the dialog is closed again by Cancel.
fn dialog_shows(w: &mut Window) -> Option<u16> {
    run_command(w, "window.snapGlue", json!({"tab": "Advanced"}));
    let shown = w.state().snap_dialog_strength("strength_grid");
    press(w, "snapglue.cancel");
    w.rest();
    shown
}

#[test]
fn ok_keeps_the_strength_with_the_persons_settings_and_cancel_keeps_nothing() {
    let host: Arc<MemoryHost> = Arc::default();
    let mut w = window_on(&host);
    set_grid_strength(&mut w, "25", "cancel");
    assert_eq!(grid_strength(&mut w), json!(5), "Cancel changed nothing");
    assert!(!saved_text(&host, &mut w).contains("grid = 25"));
    set_grid_strength(&mut w, "9", "ok");
    assert_eq!(grid_strength(&mut w), json!(9));
    let text = saved_text(&host, &mut w);
    assert!(text.contains("[snap]") && text.contains("grid = 9"), "{text}");
    assert!(!w.state().is_dirty(), "the strength marks no drawing unsaved");
    assert!(w.state_mut().execute("edit.undo", &json!({})).is_err(), "and is no undo step");
}

#[test]
fn the_program_started_again_has_the_persons_strengths() {
    let host: Arc<MemoryHost> = Arc::default();
    let mut first = window_on(&host);
    set_grid_strength(&mut first, "17", "ok");
    let _ = saved_text(&host, &mut first);
    let mut second = window_on(&host);
    assert_eq!(grid_strength(&mut second), json!(17));
    assert_eq!(dialog_shows(&mut second), Some(17));
}

#[test]
fn a_programs_snap_set_changes_the_session_and_never_the_persons_settings() {
    let host: Arc<MemoryHost> = Arc::default();
    let mut w = window_on(&host);
    set_grid_strength(&mut w, "9", "ok");
    run_command(&mut w, "snap.set", json!({"strength_grid": 40}));
    assert_eq!(grid_strength(&mut w), json!(40), "for the session");
    let text = saved_text(&host, &mut w);
    assert!(text.contains("grid = 9") && !text.contains("grid = 40"), "{text}");
    assert_eq!(dialog_shows(&mut w), Some(9), "the dialog shows the person's");
    assert_eq!(grid_strength(&mut w), json!(40), "and Cancel changes nothing");
    run_command(&mut w, "window.snapGlue", json!({"tab": "Advanced"}));
    press(&mut w, "snapglue.ok");
    w.rest();
    assert_eq!(grid_strength(&mut w), json!(9), "OK is the person's word: what the boxes show holds");
}

#[test]
fn snap_set_over_the_control_channel_is_the_sessions_and_never_kept() {
    let host: Arc<MemoryHost> = Arc::default();
    let prefs = Profile::<WindowPrefs>::open_host(host.clone(), LocaleSource::Fixed(None)).0;
    let (mut w, tx) = controlled_with(|app| app.with_prefs(prefs));
    let execute =
        |w: &mut Window, command: &str, params: Value| call(w, &tx, "engine.execute", json!({"command": command, "params": params})).unwrap();
    execute(&mut w, "file.new", json!({}));
    let answer = execute(&mut w, "snap.set", json!({"strength_grid": 40}));
    assert_eq!(answer["strength_grid"], json!(40));
    let text = saved_text(&host, &mut w);
    assert!(!text.contains("grid = 40"), "{text}");
}

#[test]
fn a_damaged_settings_file_gives_the_defaults() {
    let host: Arc<MemoryHost> = Arc::default();
    host.set_config("schema_version = 1\n[snap]\ngrid = 1000\nguides = 30\n");
    let mut w = window_on(&host);
    let answer = w.state_mut().execute("snap.settings", &json!({})).unwrap();
    assert_eq!((&answer["strength_grid"], &answer["strength_guides"]), (&json!(5), &json!(30)), "the one out of range alone");
    host.set_config("schema_version = 1\n[snap]\ngrid = \"five\"\n");
    let mut w = window_on(&host);
    assert_eq!(grid_strength(&mut w), json!(5));
}

/// The strength changed in one drawing pulls in the other, which was open all along, and in a new one.
#[test]
fn a_strength_changed_in_one_drawing_pulls_in_the_others() {
    let mut w = edit_window(SIZE);
    crate::canvas::grid_look::quarter_inch_grid(&mut w);
    run_command(&mut w, "snap.set", json!({"ruler": false, "dynamic_grid": false}));
    drag_tile_to(&mut w, "Rectangle", 4.04, 5.04);
    let (x, y, ..) = frame_of(&w, shape_ids(&w)[0]);
    assert!(near(x, 3.25, 1e-6) && near(y, 4.5, 1e-6), "3.84 pixels off the lines: on them, by the 5 of the default: {x} {y}");

    w.state_mut().open_beside(diacraft_testkit::fixtures::landscape_session()).unwrap();
    w.rest();
    set_grid_strength(&mut w, "0", "ok");
    run_command(&mut w, "window.showView", json!({"view": 1}));
    assert_eq!(grid_strength(&mut w), json!(0), "the first drawing has it");
    drag_tile_to(&mut w, "Rectangle", 9.04, 2.04);
    let (x, y, ..) = frame_of(&w, *shape_ids(&w).last().unwrap());
    assert!(near(x, 8.29, 0.02) && near(y, 1.54, 0.02), "and is snapped by it: where the pointer put it: {x} {y}");

    run_command(&mut w, "file.new", json!({}));
    assert_eq!(grid_strength(&mut w), json!(0), "a new drawing has it");
}
