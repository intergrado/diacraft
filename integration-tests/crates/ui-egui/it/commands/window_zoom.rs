//! The zoom keys never make the window's own interface larger or smaller: not with a dialog or the File view open, where they do nothing, not with a shape's text open,
//! where none of the three here zooms (Ctrl+= and Ctrl+Plus format the text there), and not with the page in front, where they zoom the drawing.

use egui::os::OperatingSystem;
use egui::{Key, Modifiers};
use serde_json::json;

use crate::edit::text::editing::{edit_window, key, shape_ids};
use crate::support::{Rest, Window, run_command};

fn zoom_percent(w: &Window) -> f64 {
    w.state().window_state()["zoomPercent"].as_f64().expect("a zoom")
}

/// The command key held: Ctrl on Windows and Linux, Command on a Mac.
fn command(os: OperatingSystem) -> Modifiers {
    let mac = os == OperatingSystem::Mac;
    Modifiers { alt: false, ctrl: !mac, shift: false, mac_cmd: mac, command: true }
}

/// Presses the command key with each zoom key on `os`: the interface keeps its scale and the drawing its zoom, and what `open` says is still open.
#[track_caller]
fn the_zoom_keys_do_nothing(w: &mut Window, os: OperatingSystem, what: &str, open: impl Fn(&Window) -> bool) {
    w.ctx.set_os(os);
    let zoom = zoom_percent(w);
    for pressed in [Key::Plus, Key::Minus, Key::Equals] {
        key(w, pressed, command(os));
        assert_eq!(w.ctx.zoom_factor(), 1.0, "{what}: {pressed:?} with the command key on {os:?} scaled the interface");
        assert_eq!(zoom_percent(w), zoom, "{what}: {pressed:?} moved the drawing on {os:?}");
        assert!(open(w), "{what}: {pressed:?} closed it on {os:?}");
    }
}

#[test]
fn the_zoom_keys_leave_the_interface_alone_with_a_dialog_open() {
    for os in [OperatingSystem::Windows, OperatingSystem::Nix, OperatingSystem::Mac] {
        let mut w = edit_window([1280.0, 900.0]);
        run_command(&mut w, "window.pageSetup", json!({"tab": "Page Size"}));
        assert!(w.state().is_modal_open(), "Page Setup is open");
        the_zoom_keys_do_nothing(&mut w, os, "Page Setup", |w| w.state().is_modal_open());
    }
}

#[test]
fn the_zoom_keys_leave_the_interface_alone_in_the_file_view() {
    for os in [OperatingSystem::Windows, OperatingSystem::Nix, OperatingSystem::Mac] {
        let mut w = edit_window([1280.0, 900.0]);
        run_command(&mut w, "window.backstage", json!({"page": "Info"}));
        the_zoom_keys_do_nothing(&mut w, os, "the File view", |w| w.state().window_state()["backstage"] == "Info");
    }
}

#[test]
fn the_zoom_keys_leave_the_interface_alone_in_a_shapes_text() {
    for os in [OperatingSystem::Windows, OperatingSystem::Nix, OperatingSystem::Mac] {
        let mut w = edit_window([1280.0, 900.0]);
        run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 4.0, "y": 4.0}));
        let ids = shape_ids(&w);
        run_command(&mut w, "edit.select", json!({"ids": ids}));
        key(&mut w, Key::F2, Modifiers::NONE);
        w.rest();
        assert_eq!(w.state().window_state()["editingText"], true, "F2 opens the text");
        the_zoom_keys_do_nothing(&mut w, os, "a shape's text", |w| w.state().window_state()["editingText"] == true);
    }
}

#[test]
fn with_the_page_in_front_the_zoom_keys_zoom_the_drawing_and_not_the_interface() {
    for os in [OperatingSystem::Windows, OperatingSystem::Nix, OperatingSystem::Mac] {
        let mut w = edit_window([1280.0, 900.0]);
        w.ctx.set_os(os);
        let start = zoom_percent(&w);
        key(&mut w, Key::Plus, command(os));
        let larger = zoom_percent(&w);
        assert!(larger > start, "Plus zooms the drawing in on {os:?}: {start} then {larger}");
        key(&mut w, Key::Minus, command(os));
        assert!(zoom_percent(&w) < larger, "Minus zooms it out on {os:?}");
        assert_eq!(w.ctx.zoom_factor(), 1.0, "{os:?}");
    }
}
