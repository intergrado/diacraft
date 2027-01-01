//! Enable transitions in File, Options, Advanced: the box shows the setting, OK sends it, and it is kept with the person's settings.

use std::sync::Arc;

use diacraft_engine::Session;
use diacraft_ui_egui::prefs_host::{LocaleSource, MemoryHost, Profile, WindowPrefs};
use eframe::App as _;
use serde_json::json;

use super::*;
use crate::support::{press, window};

fn start(host: &Arc<MemoryHost>) -> Window {
    let (profile, report) = Profile::<WindowPrefs>::open_host(host.clone(), LocaleSource::Fixed(None));
    assert!(report.notes.is_empty(), "{:?}", report.notes);
    let mut w = window(DiacraftApp::new(Session::new(), None).with_prefs(profile), [1280.0, 900.0]);
    w.rest();
    w
}

fn is_on(w: &Window) -> bool {
    w.state().window_state()["transitions"]["on"].as_bool().unwrap()
}

#[test]
fn the_box_is_ticked_at_first_and_what_ok_sends_is_kept() {
    let host: Arc<MemoryHost> = Arc::default();
    let mut w = start(&host);
    assert!(is_on(&w), "on for a new person");
    run_command(&mut w, "window.options", json!({"tab": "Advanced"}));
    press(&mut w, "options.transitions");
    assert!(is_on(&w), "nothing is sent before OK");
    press(&mut w, "options.ok");
    w.rest();
    assert!(!is_on(&w));
    w.state_mut().on_exit();
    let text = host.config_text().unwrap_or_default();
    assert!(text.contains("transitions = false"), "{text}");
    assert!(!is_on(&start(&host)), "the next start reads it");
}

#[test]
fn cancel_leaves_the_setting_and_the_command_turns_it() {
    let host: Arc<MemoryHost> = Arc::default();
    let mut w = start(&host);
    run_command(&mut w, "window.options", json!({"tab": "Advanced"}));
    press(&mut w, "options.transitions");
    press(&mut w, "options.cancel");
    w.rest();
    assert!(is_on(&w));
    for (params, want) in [(json!({}), false), (json!({}), true), (json!({"on": true}), true), (json!({"on": false}), false)] {
        run_command(&mut w, "window.transitions", params.clone());
        assert_eq!(is_on(&w), want, "{params}");
    }
}
