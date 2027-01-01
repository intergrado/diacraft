//! Command+M on a Mac's desktop minimizes the program's window whichever window or box has the keys, and leaves the drawing and its undo list alone; elsewhere, and with another modifier, it does not.

use egui::os::OperatingSystem;
use egui::{Event, Key, Modifiers, ViewportCommand, pos2};
use serde_json::json;

use crate::edit::text::editing::{edit_window, edit_window_with, key, shape_ids, type_text};
use crate::files::saving::ctrl;
use crate::host::page_host::Page;
use crate::support::pretended_desktop::Desktop;
use crate::support::{Rest, Window, commands, input, run_command};

const PANE: &str = "size_position";
const MAC_COMMAND: Modifiers = Modifiers { alt: false, ctrl: false, shift: false, mac_cmd: true, command: true };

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

fn minimized(sent: &[ViewportCommand]) -> usize {
    sent.iter().filter(|command| matches!(command, ViewportCommand::Minimized(true))).count()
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
fn command_m_on_a_mac_minimizes_the_program_window_and_repeats_nothing() {
    let (mut w, _) = page_with_rectangle();
    w.ctx.set_os(OperatingSystem::Mac);
    let before = drawing(&w);
    let mut sent = input(&mut w, event(Key::M, true, MAC_COMMAND, false));
    sent.extend(input(&mut w, event(Key::M, true, MAC_COMMAND, true)));
    sent.extend(input(&mut w, event(Key::M, false, MAC_COMMAND, false)));
    w.rest();
    sent.extend(commands(&w));
    assert_eq!(minimized(&sent), 1, "one minimize for the press, none for the repeat: {sent:?}");
    assert_eq!(drawing(&w), before, "the drawing and its undo list are as before");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn command_m_on_a_mac_works_with_a_text_edit_open_and_leaves_it_open() {
    let (mut w, id) = page_with_rectangle();
    run_command(&mut w, "edit.select", json!({"ids": [id]}));
    key(&mut w, Key::F2, Modifiers::NONE);
    type_text(&mut w, "Hi");
    assert_eq!(w.state().window_state()["editingText"], true, "the text is open");
    w.ctx.set_os(OperatingSystem::Mac);
    let before = drawing(&w);
    let sent = tap(&mut w, Key::M, MAC_COMMAND);
    assert_eq!(minimized(&sent), 1, "{sent:?}");
    assert_eq!(w.state().window_state()["editingText"], true, "the edit stays open");
    assert_eq!(drawing(&w), before, "the drawing and its undo list are as before");
}

#[test]
fn command_m_on_a_mac_works_while_a_dialog_is_open() {
    let mut w = edit_window([1280.0, 900.0]);
    w.ctx.set_os(OperatingSystem::Mac);
    run_command(&mut w, "window.pageSetup", json!({"tab": "Page Size"}));
    assert!(w.state().is_modal_open(), "Page Setup is open");
    let before = drawing(&w);
    let sent = tap(&mut w, Key::M, MAC_COMMAND);
    assert_eq!(minimized(&sent), 1, "{sent:?}");
    assert!(w.state().is_modal_open(), "the dialog stays open");
    assert_eq!(drawing(&w), before, "the drawing and its undo list are as before");
}

#[test]
fn command_m_on_a_mac_minimizes_from_a_pane_outside_and_from_its_text_box() {
    let (mut w, id) = page_with_rectangle();
    run_command(&mut w, "edit.select", json!({"ids": [id]}));
    let desktop = Desktop::under(&mut w, Some(pos2(100.0, 50.0)));
    send_out(&mut w, 1400.0);
    w.ctx.set_os(OperatingSystem::Mac);
    w.rest();
    assert!(desktop.shows(&w, PANE), "the pane stands in its own window");
    let before = drawing(&w);
    let sent = pane_key(&mut w, &desktop, Key::M, MAC_COMMAND, false);
    assert_eq!(minimized(&sent), 1, "from the pane in front: {sent:?}");
    assert!(!desktop.asked(PANE).iter().any(|command| matches!(command, ViewportCommand::Minimized(_))), "the pane's window is not minimized");
    assert!(desktop.shows(&w, PANE), "the pane stays out");
    assert_eq!(drawing(&w), before, "the drawing and its undo list are as before");
    // A text box of the pane keeps its keys, and lets a command of the program through.
    desktop.click_on(&mut w, PANE, "pane.size.width");
    desktop.text(&mut w, PANE, "7");
    let sent = pane_key(&mut w, &desktop, Key::M, MAC_COMMAND, false);
    assert_eq!(minimized(&sent), 1, "from the pane's text box: {sent:?}");
    let text = w.state().pane_field_text("pane.size.width");
    assert!(text.is_some_and(|text| text.contains('7')), "the box keeps its text and stays open: {text:?}");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn command_m_with_another_modifier_or_elsewhere_minimizes_nothing() {
    for modifiers in [Modifiers { shift: true, ..MAC_COMMAND }, Modifiers { alt: true, ..MAC_COMMAND }, Modifiers { ctrl: true, ..MAC_COMMAND }] {
        let mut w = edit_window([1280.0, 900.0]);
        w.ctx.set_os(OperatingSystem::Mac);
        let sent = tap(&mut w, Key::M, modifiers);
        assert_eq!(minimized(&sent), 0, "{modifiers:?}: {sent:?}");
    }
    for os in [OperatingSystem::Nix, OperatingSystem::Windows] {
        let mut w = edit_window([1280.0, 900.0]);
        w.ctx.set_os(os);
        let sent = tap(&mut w, Key::M, ctrl());
        assert_eq!(minimized(&sent), 0, "{os:?}: {sent:?}");
    }
    let host: std::sync::Arc<dyn diacraft_ui_egui::PageHost> = Page::new(diacraft_ui_egui::Browser::Other);
    let mut w = edit_window_with([1280.0, 900.0], |app| app.with_page_host(host));
    w.ctx.set_os(OperatingSystem::Mac);
    w.rest();
    let sent = tap(&mut w, Key::M, MAC_COMMAND);
    assert_eq!(minimized(&sent), 0, "the browser on a Mac: {sent:?}");
}
