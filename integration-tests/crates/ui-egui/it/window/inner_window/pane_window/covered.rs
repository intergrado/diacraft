//! Panes on Wayland, where a covered main window can leave a separate pane unresponsive.

use std::sync::Arc;

use egui::os::OperatingSystem::{Mac, Nix, Windows};
use egui::{Rect, pos2, vec2};
use serde_json::json;

use super::{HOME, PANE, close, docked, drawn, element, floating, is_outside, send_out, stands_at, start, two_screens};
use crate::edit::text::editing::edit_window;
use crate::support::pretended_desktop::Desktop;
use crate::support::{Rest, Window, click, drag, run_command};
use diacraft_ui_egui::prefs_host::{LocaleSource, MemoryHost, Profile, WindowPrefs};
use diacraft_ui_egui::render_worker::bundled_drawer;
use diacraft_ui_egui::{DiacraftApp, Pane};

fn wayland_window() -> (Window, Desktop) {
    let mut w = edit_window([1280.0, 900.0]);
    let desktop = Desktop::under(&mut w, None);
    w.state_mut().pretend_wayland(true);
    w.rest();
    (w, desktop)
}

#[test]
fn wayland_omits_the_menu_row_that_sends_a_pane_outside() {
    let (mut w, desktop) = wayland_window();
    run_command(&mut w, "window.paneFloat", json!({"pane": PANE, "x": 300.0, "y": 120.0, "width": 320.0, "height": 400.0}));
    let menu = element(&w, "pane.size_position.menu").rect.center();
    click(&mut w, menu);
    w.rest();
    assert!(drawn(&w, "pane.menu.dock"), "the menu is open");
    assert!(!drawn(&w, "pane.menu.outside"), "the menu cannot send the pane outside");
    assert_eq!(desktop.opened(), 0);
}

#[test]
fn wayland_explains_why_a_command_cannot_send_a_pane_outside() {
    let (mut w, desktop) = wayland_window();
    let before = floating(&w);
    let error = w.state_mut().execute("window.paneFloat", &json!({"pane": PANE, "outside": true})).unwrap_err();
    assert!(error.to_string().contains("a separate pane can stop responding on Wayland when the program's window is covered"), "{error}");
    w.rest();
    assert_eq!(floating(&w), before);
    assert_eq!(desktop.opened(), 0);
}

#[test]
fn wayland_floats_a_title_let_go_beyond_the_edge_inside() {
    let (mut w, desktop) = wayland_window();
    run_command(&mut w, "window.pane", json!({"pane": PANE, "shown": true}));
    let title = element(&w, "pane.size_position.title").rect.center();
    drag(&mut w, title, vec2(400.0, 100.0));
    w.rest();
    assert_eq!(docked(&w), json!([]));
    assert!(!is_outside(&w, &desktop));
    assert!(w.ctx.content_rect().contains_rect(element(&w, "pane.size_position").rect));
    assert_eq!(desktop.opened(), 0);
}

fn start_on_wayland(host: &Arc<MemoryHost>) -> (Window, Desktop) {
    let profile = Profile::<WindowPrefs>::open_host(host.clone(), LocaleSource::Fixed(None)).0;
    let mut app = DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None).with_inline_pictures(bundled_drawer()).with_prefs(profile);
    app.pretend_wayland(true);
    Desktop::with_window_at(app, [1280.0, 900.0], None, |_| {})
}

#[test]
fn wayland_restores_a_saved_pane_inside_and_keeps_its_outside_place() {
    let host = Arc::new(MemoryHost::default());
    let (mut w, desktop) = start(&host, &two_screens());
    send_out(&mut w, 1400.0, 40.0);
    let saved_place = desktop.rect(PANE);
    close(w);

    let (w, desktop) = start_on_wayland(&host);
    assert!(!is_outside(&w, &desktop));
    assert_eq!(floating(&w)[0]["pane"], PANE);
    assert_eq!(desktop.opened(), 0, "no outside window was opened");
    close(w);

    let (mut w, desktop) = start(&host, &two_screens());
    assert!(!is_outside(&w, &desktop), "the inside arrangement was saved");
    run_command(&mut w, "window.paneFloat", json!({"pane": PANE, "outside": true}));
    stands_at(&desktop, saved_place);
}

#[test]
fn wayland_reopens_a_pane_that_was_closed_outside_as_a_float_inside() {
    let host = Arc::new(MemoryHost::default());
    let (mut w, desktop) = start(&host, &two_screens());
    send_out(&mut w, 1400.0, 40.0);
    desktop.close(&mut w, PANE);
    close(w);

    let (mut w, desktop) = start_on_wayland(&host);
    assert!(!w.state().pane_open(Pane::SizePosition));
    run_command(&mut w, "window.pane", json!({"pane": PANE, "shown": true}));
    assert!(!is_outside(&w, &desktop));
    assert_eq!(floating(&w)[0]["pane"], PANE);
    assert_eq!(desktop.opened(), 0);
}

#[test]
fn x11_windows_and_mac_let_panes_go_outside() {
    for os in [Nix, Windows, Mac] {
        let mut w = edit_window([1280.0, 900.0]);
        w.ctx.set_os(os);
        let desktop = Desktop::under(&mut w, Some(HOME));
        w.state_mut().pretend_wayland(false);
        w.state_mut().pretend_screens(&two_screens());
        send_out(&mut w, 1400.0, 40.0);
        assert!(is_outside(&w, &desktop), "{os:?}");
        stands_at(&desktop, Rect::from_min_size(pos2(1500.0, 90.0), vec2(300.0, 400.0)));
    }
}
