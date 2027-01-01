//! File, Options, Advanced: the maximum number of undos (`window.maxUndos`), one of the person's settings: 0 to 1000, 1000 at first, kept with the settings, applied at once to every open drawing and to each drawing opened later, and no step of any drawing.

use std::sync::Arc;

use diacraft_ui_egui::prefs_host::{LocaleSource, MemoryHost, Profile, WindowPrefs};
use diacraft_ui_egui::{DiacraftApp, start_session};
use egui::{Key, Modifiers};
use serde_json::json;

use crate::edit::text::editing::{key, type_text};
use crate::features::format::connector_fill::hit;
use crate::support::{Rest, Window, press, run_command, window};

const SIZE: [f32; 2] = [1400.0, 900.0];

/// The window's value of the setting, as its state says it.
fn max_undos(w: &Window) -> Option<u64> {
    w.state().window_state().get("maxUndos").and_then(serde_json::Value::as_u64)
}

/// A window with a profile in `host`.
fn profile_window(host: &Arc<MemoryHost>) -> Window {
    let (profile, _) = Profile::<WindowPrefs>::open_host(host.clone(), LocaleSource::Fixed(None));
    window(DiacraftApp::new(start_session(), None).with_prefs(profile), SIZE)
}

/// The number of steps the open drawing keeps.
fn kept_steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |history| history.undo_len())
}

/// The setting is 1000 at first, takes 0 to 1000 through `window.maxUndos`, refuses anything else in words, is no step of the drawing, and comes back after a restart.
#[test]
fn the_maximum_number_of_undos_is_a_setting_from_0_to_1000() {
    let host = Arc::new(MemoryHost::default());
    let mut w = profile_window(&host);
    w.rest();
    assert_eq!(max_undos(&w), Some(1000), "1000 at first");
    let untouched = |w: &Window| {
        let session = w.state().session();
        (session.revision(), session.history().unwrap().undo_len(), w.state().is_dirty())
    };
    let before = untouched(&w);
    for refused in [json!({"count": 1001}), json!({"count": -1}), json!({"count": "3"}), json!({"count": 2.5}), json!({})] {
        let said = w.state_mut().execute("window.maxUndos", &refused).unwrap_err().to_string();
        assert!(said.contains("whole number from 0 to 1000"), "{refused}: {said}");
        assert_eq!(max_undos(&w), Some(1000), "{refused} changed nothing");
        assert_eq!(untouched(&w), before, "{refused} changed nothing in the drawing");
    }
    let done = w.state_mut().execute("window.maxUndos", &json!({"count": 3}));
    assert!(done.is_ok(), "window.maxUndos: {done:?}");
    w.rest();
    assert_eq!(max_undos(&w), Some(3));
    assert_eq!(untouched(&w), before, "the setting is no step of the drawing");
    w.state_mut().prefs_mut().unwrap().flush().unwrap();
    let text = host.config_text().unwrap();
    assert!(text.contains("max_undos = 3"), "kept with the settings: {text}");

    let mut again = profile_window(&host);
    again.rest();
    assert_eq!(max_undos(&again), Some(3), "the value after a restart");
    assert_eq!(again.state().session().history().unwrap().limit(), 3, "and it applies to the drawing of the new window");
}

/// With a limit of three, four edits leave three steps: three are undone, and the fourth undo is refused.
#[test]
fn a_limit_of_three_keeps_three_of_four_edits() {
    let host = Arc::new(MemoryHost::default());
    let mut w = profile_window(&host);
    w.rest();
    let done = w.state_mut().execute("window.maxUndos", &json!({"count": 3}));
    assert!(done.is_ok(), "window.maxUndos: {done:?}");
    w.rest();
    let page = w.state().session().document().unwrap().pages.get(0).unwrap().id;
    for i in 0..4 {
        run_command(&mut w, "page.rename", json!({"id": page, "name": format!("name {i}")}));
    }
    assert_eq!(kept_steps(&w), 3, "only three steps are kept");
    for _ in 0..3 {
        run_command(&mut w, "edit.undo", json!({}));
    }
    let name = w.state().session().document().unwrap().pages.get(0).unwrap().name.to_string();
    assert_eq!(name, "name 0", "three edits are undone; the first edit stays");
    let fourth = w.state_mut().execute("edit.undo", &json!({}));
    assert!(fourth.is_err(), "the oldest step is gone: {fourth:?}");
}

/// With a limit of zero an edit keeps no step: Undo is gray and the drawing counts as changed; back at 1000 a step is kept again.
#[test]
fn a_limit_of_zero_leaves_undo_gray_and_the_drawing_changed() {
    let host = Arc::new(MemoryHost::default());
    let mut w = profile_window(&host);
    w.rest();
    let done = w.state_mut().execute("window.maxUndos", &json!({"count": 0}));
    assert!(done.is_ok(), "window.maxUndos: {done:?}");
    w.rest();
    let page = w.state().session().document().unwrap().pages.get(0).unwrap().id;
    run_command(&mut w, "page.rename", json!({"id": page, "name": "changed"}));
    assert_eq!(kept_steps(&w), 0, "no step is kept");
    assert!(w.state().is_dirty(), "the drawing counts as changed");
    let undo = w.state().element("qat.Undo").expect("Undo is drawn");
    assert!(!undo.enabled, "Undo is gray");
    let second = w.state_mut().execute("page.rename", &json!({"id": page, "name": "again"}));
    assert!(second.is_ok(), "everything else works: {second:?}");
    assert_eq!(kept_steps(&w), 0);
    let raised = w.state_mut().execute("window.maxUndos", &json!({"count": 1000}));
    assert!(raised.is_ok(), "back to 1000: {raised:?}");
    w.rest();
    assert_eq!(max_undos(&w), Some(1000), "back to 1000");
    assert_eq!(w.state().session().history().unwrap().limit(), 1000);
    run_command(&mut w, "page.rename", json!({"id": page, "name": "kept"}));
    assert_eq!(kept_steps(&w), 1, "a step is kept again");
}

/// A change takes effect at once on every open drawing, and on a drawing opened after it.
#[test]
fn the_limit_applies_to_every_open_drawing_and_to_one_opened_after() {
    let host = Arc::new(MemoryHost::default());
    let mut w = profile_window(&host);
    w.rest();
    let opened = w.state_mut().execute("window.openDrawing", &json!({"template": "basic_flowchart"}));
    assert!(opened.is_ok(), "a second drawing opens: {opened:?}");
    w.rest();
    let second = opened.unwrap()["drawing"].as_u64().unwrap();
    let numbers = [1, second];
    let done = w.state_mut().execute("window.maxUndos", &json!({"count": 3}));
    assert!(done.is_ok(), "window.maxUndos: {done:?}");
    w.rest();
    for number in &numbers {
        let session = w.state().session_numbered(*number).expect("the drawing is open");
        assert_eq!(session.history().unwrap().limit(), 3, "drawing {number} takes the limit at OK");
    }
    let opened = w.state_mut().execute("window.openDrawing", &json!({"template": "basic_flowchart"}));
    assert!(opened.is_ok(), "a drawing opens after the change: {opened:?}");
    w.rest();
    let third = opened.unwrap()["drawing"].as_u64().unwrap();
    let session = w.state().session_numbered(third).expect("the drawing opened after the change");
    assert_eq!(session.history().unwrap().limit(), 3, "the drawing opened after the change takes the limit");
}

/// The Options, Advanced box shows the setting, refuses a number out of range in words, and OK sends it; Cancel sends nothing.
#[test]
fn the_options_box_sets_the_maximum_number_of_undos() {
    let host = Arc::new(MemoryHost::default());
    let mut w = profile_window(&host);
    w.rest();
    run_command(&mut w, "window.options", json!({"tab": "Advanced"}));
    let box_drawn = w.state().element("options.maxUndos").is_some_and(|element| element.enabled);
    assert!(box_drawn, "the box is drawn in Editing options");
    let type_in = |w: &mut Window, text: &str| {
        hit(w, "options.maxUndos");
        key(w, Key::A, Modifiers::COMMAND);
        type_text(w, text);
    };
    for refused in ["-1", "many", "1001", "2.5"] {
        type_in(&mut w, refused);
        press(&mut w, "options.ok");
        assert_eq!(w.state().options_dialog_tab(), Some("Advanced"), "{refused:?}: the dialog stays open");
        assert_eq!(w.state().options_dialog_error(), Some("Type a whole number from 0 to 1000."), "{refused:?}");
        assert_eq!(max_undos(&w), Some(1000), "{refused:?} changed nothing");
    }
    type_in(&mut w, "3");
    press(&mut w, "options.ok");
    w.rest();
    assert!(w.state().options_dialog_tab().is_none(), "OK closed the dialog");
    assert_eq!(max_undos(&w), Some(3));
    run_command(&mut w, "window.options", json!({"tab": "Advanced"}));
    type_in(&mut w, "7");
    press(&mut w, "options.cancel");
    assert_eq!(max_undos(&w), Some(3), "Cancel sends nothing");
    assert_eq!(w.state().ui_panics(), 0);
}

/// A settings file without the value, or with -5, "many" or 5000, holds 1000, with no message box.
#[test]
fn a_missing_or_bad_value_in_the_settings_file_reads_1000_without_a_message() {
    for line in [None, Some("-5"), Some("\"many\""), Some("5000")] {
        let host = Arc::new(MemoryHost::default());
        let config = match line {
            Some(value) => format!("[interface]\nmax_undos = {value}\n"),
            None => "[interface]\n".to_owned(),
        };
        host.set_config(&config);
        let (profile, report) = Profile::<WindowPrefs>::open_host(host.clone(), LocaleSource::Fixed(None));
        let value = serde_json::to_value(profile.get()).unwrap();
        assert_eq!(value["interface"]["max_undos"].as_u64(), Some(1000), "{line:?}: the value is 1000");
        assert!(report.notes.is_empty(), "{line:?}: no message box: {:?}", report.notes);
        assert!(report.sentence().is_none(), "{line:?}: no sentence to show: {report:?}");
        let mut w = profile_window(&host);
        w.rest();
        assert_eq!(max_undos(&w), Some(1000), "{line:?}: the window holds 1000");
    }
}

/// The Options, Advanced box is in the section of editing, below Enable AutoConnect and above the section of Display.
#[test]
fn the_options_box_stands_in_editing_options() {
    let host = Arc::new(MemoryHost::default());
    let mut w = profile_window(&host);
    w.rest();
    run_command(&mut w, "window.options", json!({"tab": "Advanced"}));
    let Some(at) = w.state().element("options.maxUndos").map(|element| element.rect) else {
        panic!("options.maxUndos is not drawn");
    };
    let autoconnect = w.state().element("options.enableAutoConnect").expect("Enable AutoConnect is drawn").rect;
    let display = w.state().element("options.shapesTips").expect("Display opens").rect;
    assert!(at.top() >= autoconnect.bottom() && at.bottom() <= display.top(), "in Editing options: {at:?} between {autoconnect:?} and {display:?}");
}
