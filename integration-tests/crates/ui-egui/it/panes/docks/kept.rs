//! The arrangement of the panes from one start of the program to the next: with the person's settings, in no drawing, and with what the settings hold wrong left out.

use std::sync::Arc;

use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::prefs_host::{LocaleSource, MemoryHost, Profile, WindowPrefs};
use diacraft_ui_egui::render_worker::bundled_drawer;
use egui::{Rect, vec2};
use serde_json::{Value, json};

use super::{SIZE, click_on, dock, drag_line, drawn, open, panes_at, rect_of, state};
use crate::support::{Rest, Window, elements_named, fast_window, run_command};

/// A start of the program with the settings of `host`.
fn start(host: &Arc<MemoryHost>, size: [f32; 2]) -> Window {
    let profile = Profile::<WindowPrefs>::open_host(host.clone(), LocaleSource::Fixed(None)).0;
    let app = DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None).with_inline_pictures(bundled_drawer()).with_prefs(profile);
    let mut w = fast_window(app, size);
    w.rest();
    w
}

/// Closes the program: what waits to be saved is saved.
fn close(mut w: Window) {
    w.rest();
    w.state_mut().prefs_mut().expect("the window has its settings").flush().unwrap();
}

/// Everything the window says of where the panes stand.
fn arrangement(w: &Window) -> Value {
    json!([
        state(w, "paneDocks"),
        state(w, "paneFloating"),
        state(w, "shapesDock"),
        state(w, "shapesFloating"),
        state(w, "shapesCollapsed"),
        state(w, "paneAutoHide"),
        state(w, "paneAutoFit"),
        state(w, "externalData")["dock"],
    ])
}

fn places(w: &Window) -> Vec<(String, Rect)> {
    let mut found: Vec<(String, Rect)> =
        elements_named(w, "pane.").into_iter().filter(|(name, _, _)| name.matches('.').count() == 1).map(|(n, r, _)| (n, r)).collect();
    found.push(("shapes".to_owned(), rect_of(w, "shapes.pane")));
    found.sort_by(|a, b| a.0.cmp(&b.0));
    found
}

/// Docked at each side with its size and its tabs, folded by AutoHide, and floating at its place: all of it is there at the next start, and the start writes nothing.
#[test]
fn the_whole_arrangement_is_there_at_the_next_start() {
    let host = Arc::new(MemoryHost::default());
    let mut w = start(&host, SIZE);
    dock(&mut w, "size_position", "left");
    open(&mut w, "pan_zoom");
    run_command(&mut w, "window.paneDock", json!({"pane": "pan_zoom", "with": "size_position"}));
    dock(&mut w, "drawing_explorer", "left");
    let line = rect_of(&w, "panes.left.border.0").center();
    drag_line(&mut w, line, vec2(0.0, 90.0));
    let edge = rect_of(&w, "panes.left").right_center() - vec2(1.0, 0.0);
    drag_line(&mut w, edge, vec2(60.0, 0.0));
    dock(&mut w, "shape_data", "top");
    run_command(&mut w, "window.externalData", json!({"shown": true}));
    open(&mut w, "comments");
    run_command(&mut w, "window.paneAutoHide", json!({"pane": "comments", "on": true}));
    run_command(&mut w, "window.paneFloat", json!({"pane": "format_shape", "floating": true, "x": 700, "y": 330, "width": 300, "height": 260}));
    run_command(&mut w, "window.paneAutoFit", json!({"pane": "size_position", "on": false}));
    run_command(&mut w, "window.paneAutoFit", json!({"pane": "shape_data", "on": true}));
    dock(&mut w, "shapes", "right");
    click_on(&mut w, "pane.tab.size_position");
    let (before, stood) = (arrangement(&w), places(&w));
    close(w);
    let text = host.config_text().expect("the arrangement is saved");
    assert!(text.contains("[interface.docks.panes.size_position]"), "{text}");

    let w = start(&host, SIZE);
    assert_eq!(arrangement(&w), before);
    for ((name, was), (again, is)) in stood.iter().zip(places(&w)) {
        assert_eq!(*name, again);
        assert!((was.min - is.min).length() < 1.5 && (was.size() - is.size()).length() < 1.5, "{name}: {was:?} {is:?}");
    }
    assert!(drawn(&w, "pane.size.x"), "the same tab is on top");
    close(w);
    assert_eq!(host.config_text().unwrap(), text, "a start that changes nothing writes nothing");
}

/// The first start of all shows what a first start showed before, and writes nothing.
#[test]
fn a_first_start_shows_what_it_always_did() {
    let host = Arc::new(MemoryHost::default());
    let w = start(&host, SIZE);
    let plain = crate::edit::text::editing::edit_window(SIZE);
    assert_eq!(arrangement(&w), arrangement(&plain));
    close(w);
    let text = host.config_text().unwrap_or_default();
    assert!(!text.contains("[interface.docks.panes."), "{text}");
}

/// Opening a drawing changes nothing of the panes, and a pane that shows what a command found is closed at the next start.
#[test]
fn a_drawing_brings_no_panes_and_a_result_does_not_come_back() {
    let host = Arc::new(MemoryHost::default());
    let mut w = start(&host, SIZE);
    dock(&mut w, "size_position", "top");
    run_command(&mut w, "window.checkDiagram", json!({}));
    let before = arrangement(&w);
    run_command(&mut w, "file.new", json!({}));
    assert_eq!(arrangement(&w), before);
    close(w);
    let mut w = start(&host, SIZE);
    assert_eq!((panes_at(&w, "top"), state(&w, "panes")), (json!([["size_position"]]), json!([])));
    // A pane that was closed opens where it was.
    run_command(&mut w, "window.pane", json!({"pane": "size_position", "shown": false}));
    close(w);
    let mut w = start(&host, SIZE);
    assert_eq!(panes_at(&w, "top"), json!([]));
    open(&mut w, "size_position");
    assert_eq!(panes_at(&w, "top"), json!([["size_position"]]));
}

/// A small window makes a dock thinner, and what the person gave it comes back with the room, in this run and at the next start.
#[test]
fn a_small_window_does_not_take_the_size_a_person_gave() {
    let host = Arc::new(MemoryHost::default());
    let mut w = start(&host, SIZE);
    dock(&mut w, "size_position", "right");
    let edge = rect_of(&w, "panes").left_center() + vec2(1.0, 0.0);
    drag_line(&mut w, edge, vec2(-140.0, 0.0));
    let wide = rect_of(&w, "panes").width();
    assert!((wide - 420.0).abs() < 2.5, "{wide}");
    w.set_size(vec2(700.0, 600.0));
    w.rest();
    assert!(rect_of(&w, "panes").width() < 320.0);
    w.set_size(vec2(1280.0, 900.0));
    w.rest();
    assert!((rect_of(&w, "panes").width() - wide).abs() < 1.0);
    close(w);
    // The program starts in a small window and is made larger.
    let mut w = start(&host, [700.0, 600.0]);
    w.set_size(vec2(1280.0, 900.0));
    w.rest();
    assert!((rect_of(&w, "panes").width() - wide).abs() < 1.0, "{} {wide}", rect_of(&w, "panes").width());
}

/// A floating pane is where it was put, also when the program starts in a small window and is made larger. A start that shows it elsewhere for a while writes nothing.
#[test]
fn a_floating_pane_is_where_it_was_after_a_start_in_a_small_window() {
    const LARGE: [f32; 2] = [1600.0, 1000.0];
    let host = Arc::new(MemoryHost::default());
    let mut w = start(&host, LARGE);
    run_command(&mut w, "window.paneFloat", json!({"pane": "pan_zoom", "floating": true, "x": 1250, "y": 640, "width": 300, "height": 330}));
    run_command(&mut w, "window.paneFloat", json!({"pane": "size_position", "floating": true, "x": 900, "y": 300, "width": 320}));
    let names = ["pane.pan_zoom", "pane.size_position"];
    let stood = names.map(|name| rect_of(&w, name));
    close(w);
    let text = host.config_text().unwrap();
    let mut w = start(&host, [700.0, 500.0]);
    let screen = w.ctx.content_rect().expand(0.5);
    assert!(names.iter().all(|name| screen.contains_rect(rect_of(&w, name))), "held inside the small window");
    w.set_size(LARGE.into());
    w.rest();
    for (name, was) in names.into_iter().zip(stood) {
        let is = rect_of(&w, name);
        assert!((is.min - was.min).length() < 1.0 && (is.size() - was.size()).length() < 1.0, "{name}: {was:?} {is:?}");
    }
    close(w);
    assert_eq!(host.config_text().unwrap(), text);
}

/// The height that AutoFit gives a pane is not a person's: another selection changes it and writes nothing.
#[test]
fn the_height_of_the_rows_is_not_kept() {
    let host = Arc::new(MemoryHost::default());
    let mut w = start(&host, SIZE);
    run_command(&mut w, "window.paneFloat", json!({"pane": "size_position", "floating": true, "x": 700, "y": 220, "width": 300}));
    let high = rect_of(&w, "pane.size_position").height();
    w.state_mut().prefs_mut().unwrap().flush().unwrap();
    let text = host.config_text().unwrap();
    crate::edit::text::editing::drag_tile_to(&mut w, "Rectangle", 3.0, 5.0);
    assert!((rect_of(&w, "pane.size_position").height() - high).abs() > 4.0, "the rows of a shape are others");
    close(w);
    let again = host.config_text().unwrap();
    let docks =
        |text: &str| text.split("\n[").filter(|part| part.starts_with("interface.docks")).map(|part| part.trim().to_owned()).collect::<Vec<_>>();
    assert!(!docks(&text).is_empty());
    assert_eq!(docks(&again), docks(&text));
    let w = start(&host, SIZE);
    assert!((rect_of(&w, "pane.size_position").height() - high).abs() < 1.0);
}

/// What the settings hold wrong is left out with a note, and the rest is there.
#[test]
fn settings_that_do_not_read_cost_what_is_wrong_and_no_more() {
    let host = Arc::new(MemoryHost::default());
    host.set_config(
        "[interface.docks.sizes]\ntop = \"high\"\nleft = 320\n\
         [interface.docks.panes.size_position]\nopen = true\nside = \"left\"\nshare = \"much\"\n\
         [interface.docks.panes.pan_zoom]\nopen = true\nside = \"nowhere\"\n\
         [interface.docks.panes.no_such_pane]\nopen = true\nside = \"top\"\n\
         [interface.docks.panes.comments]\nopen = true\nfloats = true\nx = 1e300\ny = -4\nwidth = 300\nheight = 280\n\
         [interface.docks.panes.format_shape]\nopen = 3\nside = \"top\"\n",
    );
    let (profile, report) = Profile::<WindowPrefs>::open_host(host.clone(), LocaleSource::Fixed(None));
    assert!(report.notes.iter().any(|note| note.contains("The arrangement of the panes left out")), "{:?}", report.notes);
    let app = DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None).with_inline_pictures(bundled_drawer()).with_prefs(profile);
    let mut w = fast_window(app, SIZE);
    w.rest();
    assert_eq!((panes_at(&w, "left"), panes_at(&w, "right")), (json!([["size_position"]]), json!([["pan_zoom"]])));
    assert!((rect_of(&w, "panes.left").width() - 320.0).abs() < 1.0);
    let floating = rect_of(&w, "pane.comments");
    assert!(w.ctx.content_rect().contains_rect(floating) && (floating.size() - vec2(300.0, 280.0)).length() < 1.0, "{floating:?}");
    open(&mut w, "format_shape");
    assert_eq!(panes_at(&w, "top"), json!([["format_shape"]]));
    assert_eq!(w.state().ui_panics(), 0);
}

/// Two windows of the program: each writes what is changed in it, and the next start has what was changed last.
#[test]
fn of_two_windows_the_last_change_counts() {
    let host = Arc::new(MemoryHost::default());
    let (mut one, mut two) = (start(&host, SIZE), start(&host, SIZE));
    dock(&mut one, "size_position", "left");
    one.state_mut().prefs_mut().unwrap().flush().unwrap();
    dock(&mut two, "size_position", "top");
    dock(&mut two, "pan_zoom", "top");
    close(two);
    // The first window closes last and has changed nothing since.
    close(one);
    let w = start(&host, SIZE);
    assert_eq!((panes_at(&w, "left"), panes_at(&w, "top")), (json!([]), json!([["size_position"], ["pan_zoom"]])));
}

/// A window with no settings arranges its panes for as long as it runs.
#[test]
fn a_window_with_no_settings_keeps_nothing() {
    let mut w = crate::edit::text::editing::edit_window(SIZE);
    dock(&mut w, "size_position", "left");
    drop(w);
    let w = crate::edit::text::editing::edit_window(SIZE);
    assert_eq!(panes_at(&w, "left"), json!([]));
}
