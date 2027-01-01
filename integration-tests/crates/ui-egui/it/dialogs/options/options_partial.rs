//! File, Options, Advanced: "Select shapes partially within area" is kept with the person's settings, by OK of the dialog and by the command
//! `window.selectPartially` alike. A window that is open keeps the value it has read, and one that starts later has the new one.

use std::sync::Arc;

use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::prefs_host::{LocaleSource, MemoryHost, Profile, WindowPrefs};
use eframe::App;
use serde_json::json;

use crate::support::{Rest, Window, press, run_command, window};

/// A window on a drawing whose settings are in `host`, drawn until it settles.
fn start(host: &Arc<MemoryHost>) -> Window {
    let (profile, _) = Profile::<WindowPrefs>::open_host(host.clone(), LocaleSource::Fixed(None));
    let session = diacraft_testkit::fixtures::landscape_session();
    let mut w = window(DiacraftApp::new(session, None).with_prefs(profile), [1280.0, 900.0]);
    w.rest();
    w
}

fn quit(mut w: Window) {
    w.state_mut().on_exit();
}

fn open_advanced(w: &mut Window) {
    run_command(w, "window.options", json!({"tab": "Advanced"}));
}

fn choose(w: &mut Window, name: &str) {
    press(w, name);
    w.rest();
}

/// Ticked in Options, Advanced, and chosen with OK, it is kept in the settings and the next window starts with it ticked.
#[test]
fn select_shapes_partially_is_kept_with_the_settings_across_windows() {
    let host: Arc<MemoryHost> = Arc::default();
    let mut first = start(&host);
    open_advanced(&mut first);
    assert_eq!(first.state().options_dialog_shows_partial(), Some(false), "off at first");
    choose(&mut first, "options.partial");
    choose(&mut first, "options.ok");
    assert_eq!(first.state().window_state()["selectPartially"], json!(true));
    quit(first);
    let text = host.config_text().unwrap_or_default();
    assert!(text.contains("select_partial = true"), "the setting is kept in the settings file:\n{text}");
    let mut second = start(&host);
    assert_eq!(second.state().window_state()["selectPartially"], json!(true), "the next window starts with it ticked");
    open_advanced(&mut second);
    assert_eq!(second.state().options_dialog_shows_partial(), Some(true), "Options shows it ticked again");
}

/// The command `window.selectPartially` sets the person's setting: it is in the settings file, a window that was open already keeps the value it has read, and a
/// window that starts later has the new one.
#[test]
fn the_partial_command_sets_the_setting_that_windows_started_later_read() {
    let host: Arc<MemoryHost> = Arc::default();
    let mut first = start(&host);
    let mut open_already = start(&host);
    run_command(&mut first, "window.selectPartially", json!({"on": true}));
    assert_eq!(first.state().window_state()["selectPartially"], json!(true), "the window it was sent to");
    quit(first);
    let text = host.config_text().unwrap_or_default();
    assert!(text.contains("select_partial = true"), "a program's choice is kept in the settings file:\n{text}");
    open_already.rest();
    assert_eq!(open_already.state().window_state()["selectPartially"], json!(false), "a window that was open keeps the value it has read");
    let mut later = start(&host);
    assert_eq!(later.state().window_state()["selectPartially"], json!(true), "a window that starts later has the new value");
    open_advanced(&mut later);
    assert_eq!(later.state().options_dialog_shows_partial(), Some(true), "and its box shows it");
    run_command(&mut later, "window.selectPartially", json!({}));
    assert_eq!(later.state().window_state()["selectPartially"], json!(false), "no `on` flips it");
    quit(later);
    let text = host.config_text().unwrap_or_default();
    assert!(!text.contains("select_partial = true"), "and that is kept too:\n{text}");
}
