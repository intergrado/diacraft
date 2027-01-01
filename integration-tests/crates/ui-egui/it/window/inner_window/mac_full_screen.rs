//! Control+Command+F on a Mac's desktop puts the drawing window into full screen and out of it again, from the main window or a pane outside,
//! leaves an open text edit open, does nothing in Presentation Mode, and does not open Find; elsewhere it asks no full screen.

use egui::os::OperatingSystem;
use egui::{Event, Key, Modifiers, ViewportCommand, ViewportId, pos2};
use serde_json::json;

use crate::edit::text::editing::{edit_window, edit_window_with, key, shape_ids, type_text};
use crate::files::saving::ctrl;
use crate::host::page_host::Page;
use crate::support::pretended_desktop::Desktop;
use crate::support::{Rest, Window, commands, input, run_command};

const PANE: &str = "size_position";
const MAC_COMMAND: Modifiers = Modifiers { alt: false, ctrl: false, shift: false, mac_cmd: true, command: true };
const CONTROL_COMMAND: Modifiers = Modifiers { alt: false, ctrl: true, shift: false, mac_cmd: true, command: true };

fn event(key: Key, pressed: bool, modifiers: Modifiers, repeat: bool) -> Event {
    Event::Key { key, physical_key: None, pressed, repeat, modifiers }
}

/// A press and release of `key` with `modifiers` in the program's window: every viewport command sent on the way.
fn tap(w: &mut Window, key: Key, modifiers: Modifiers) -> Vec<ViewportCommand> {
    let mut sent = input(w, event(key, true, modifiers, false));
    sent.extend(input(w, event(key, false, modifiers, false)));
    w.rest();
    sent.extend(commands(w));
    sent
}

fn full_screen_asks(sent: &[ViewportCommand]) -> Vec<bool> {
    sent.iter().filter_map(|command| if let ViewportCommand::Fullscreen(on) = command { Some(*on) } else { None }).collect()
}

fn set_full_screen(w: &mut Window, on: bool) {
    w.input_mut().viewports.entry(ViewportId::ROOT).or_default().fullscreen = Some(on);
    w.rest();
}

/// The drawing, its revision and the two sides of its undo list, all as the window holds them.
fn drawing(w: &Window) -> (Option<diacraft_engine::doc::Document>, u64, Vec<String>, Vec<String>) {
    let session = w.state().session();
    let undo = session.history().map(|history| history.undo_labels().map(str::to_owned).collect()).unwrap_or_default();
    let redo = session.history().map(|history| history.redo_labels().map(str::to_owned).collect()).unwrap_or_default();
    (session.document().cloned(), session.revision(), undo, redo)
}

fn send_out(w: &mut Window, x: f32) {
    run_command(w, "window.paneFloat", json!({"pane": PANE, "outside": true, "x": x, "y": 200.0, "width": 300.0, "height": 400.0}));
}

/// Sends a press and release of `key` to the window of `pane` and collects the program's commands over the frames that follow.
fn pane_key(w: &mut Window, desktop: &Desktop, key: Key, modifiers: Modifiers, repeat: bool) -> Vec<ViewportCommand> {
    desktop.input(w, PANE, event(key, true, modifiers, repeat));
    let mut sent = commands(w);
    desktop.input(w, PANE, event(key, false, modifiers, false));
    sent.extend(commands(w));
    for _ in 0..4 {
        w.step();
        sent.extend(commands(w));
    }
    w.rest();
    sent.extend(commands(w));
    sent
}

fn page_with_rectangle() -> (Window, u32) {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 4.0, "y": 5.0}));
    let id = shape_ids(&w)[0];
    (w, id)
}

#[test]
fn control_command_f_on_a_mac_enters_and_leaves_full_screen_and_repeats_nothing() {
    let mut w = edit_window([1280.0, 900.0]);
    w.ctx.set_os(OperatingSystem::Mac);
    let before = drawing(&w);
    let mut sent = input(&mut w, event(Key::F, true, CONTROL_COMMAND, false));
    sent.extend(input(&mut w, event(Key::F, true, CONTROL_COMMAND, true)));
    sent.extend(input(&mut w, event(Key::F, false, CONTROL_COMMAND, false)));
    w.rest();
    sent.extend(commands(&w));
    assert_eq!(full_screen_asks(&sent), vec![true], "one full screen for the press, none for the repeat: {sent:?}");
    set_full_screen(&mut w, true);
    let sent = tap(&mut w, Key::F, CONTROL_COMMAND);
    assert_eq!(full_screen_asks(&sent), vec![false], "out of full screen: {sent:?}");
    assert_eq!(drawing(&w), before, "the drawing and its undo list are as before");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn control_command_f_on_a_mac_works_with_a_text_edit_open_and_leaves_it_open() {
    let (mut w, id) = page_with_rectangle();
    run_command(&mut w, "edit.select", json!({"ids": [id]}));
    key(&mut w, Key::F2, Modifiers::NONE);
    type_text(&mut w, "Hi");
    assert_eq!(w.state().window_state()["editingText"], true, "the text is open");
    w.ctx.set_os(OperatingSystem::Mac);
    let sent = tap(&mut w, Key::F, CONTROL_COMMAND);
    assert_eq!(full_screen_asks(&sent), vec![true], "{sent:?}");
    assert_eq!(w.state().window_state()["editingText"], true, "the edit stays open");
}

#[test]
fn control_command_f_on_a_mac_does_nothing_in_presentation_mode() {
    let mut w = edit_window([1280.0, 900.0]);
    w.ctx.set_os(OperatingSystem::Mac);
    run_command(&mut w, "window.presentation", json!({"on": true}));
    assert!(w.state().presenting(), "the mode is on");
    set_full_screen(&mut w, true);
    let sent = tap(&mut w, Key::F, CONTROL_COMMAND);
    assert!(w.state().presenting(), "the mode stays on");
    assert!(full_screen_asks(&sent).is_empty(), "the mode's full screen is left alone: {sent:?}");
}

#[test]
fn control_command_f_on_a_mac_works_from_a_pane_outside() {
    let mut w = edit_window([1280.0, 900.0]);
    let desktop = Desktop::under(&mut w, Some(pos2(100.0, 50.0)));
    send_out(&mut w, 1400.0);
    w.ctx.set_os(OperatingSystem::Mac);
    w.rest();
    assert!(desktop.shows(&w, PANE), "the pane stands in its own window");
    let sent = pane_key(&mut w, &desktop, Key::F, CONTROL_COMMAND, false);
    assert_eq!(full_screen_asks(&sent), vec![true], "from the pane in front: {sent:?}");
    assert!(
        !desktop.asked(PANE).iter().any(|command| matches!(command, ViewportCommand::Fullscreen(_))),
        "the pane's window is not asked for full screen"
    );
    assert!(desktop.shows(&w, PANE), "the pane stays out");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn control_command_f_on_a_mac_opens_no_find_and_command_f_still_opens_it() {
    let mut w = edit_window([1280.0, 900.0]);
    w.ctx.set_os(OperatingSystem::Mac);
    let sent = tap(&mut w, Key::F, CONTROL_COMMAND);
    assert_eq!(full_screen_asks(&sent), vec![true], "{sent:?}");
    assert!(w.state().window_state()["find"].is_null(), "Control+Command+F opens no Find dialog");
    let sent = tap(&mut w, Key::F, MAC_COMMAND);
    assert!(full_screen_asks(&sent).is_empty(), "Command+F asks no full screen: {sent:?}");
    assert_eq!(w.state().window_state()["find"]["mode"], "find", "Command+F is still Find");
}

#[test]
fn control_command_f_elsewhere_asks_no_full_screen() {
    for os in [OperatingSystem::Nix, OperatingSystem::Windows] {
        let mut w = edit_window([1280.0, 900.0]);
        w.ctx.set_os(os);
        let sent = tap(&mut w, Key::F, ctrl());
        assert!(full_screen_asks(&sent).is_empty(), "{os:?}: {sent:?}");
    }
    let host: std::sync::Arc<dyn diacraft_ui_egui::PageHost> = Page::new(diacraft_ui_egui::Browser::Other);
    let mut w = edit_window_with([1280.0, 900.0], |app| app.with_page_host(host));
    w.ctx.set_os(OperatingSystem::Mac);
    w.rest();
    let sent = tap(&mut w, Key::F, CONTROL_COMMAND);
    assert!(full_screen_asks(&sent).is_empty(), "the browser on a Mac: {sent:?}");
}
