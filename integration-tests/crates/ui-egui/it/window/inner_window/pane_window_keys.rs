//! The keyboard and what is typed in a pane outside the program's window (`inner_window/outside/keyboard.rs`): shortcuts work with the pane in front and plain keys stay in it, a text
//! box keeps its own, a value typed is sent when the box is left, by a press in the program's window or a dialog too, and F6 goes from window to window.

use egui::{Key, Modifiers, ViewportCommand, pos2};
use serde_json::{Value, json};

use crate::edit::text::editing::{at, drag_tile_to, edit_window, frame_of, key, shape_ids};
use crate::files::recovery_start::{copies_on_disk, let_the_interval_pass, start};
use crate::files::saving::ctrl;
use crate::support::pretended_desktop::Desktop;
use crate::support::{Rest, TempDir, Window, button, click, commands, move_to, press, run_command};

const PANE: &str = "size_position";

/// A drawing with one rectangle, which is selected, and Size & Position in a window of its own beside the program's.
fn a_shape_and_a_pane_outside() -> (Window, Desktop, u32) {
    let mut w = edit_window([1280.0, 900.0]);
    let desktop = Desktop::under(&mut w, Some(pos2(100.0, 50.0)));
    drag_tile_to(&mut w, "Rectangle", 4.0, 5.0);
    let id = shape_ids(&w)[0];
    send_out(&mut w, 1400.0);
    (w, desktop, id)
}

fn send_out(w: &mut Window, x: f32) {
    run_command(w, "window.paneFloat", json!({"pane": PANE, "outside": true, "x": x, "y": 200.0, "width": 300.0, "height": 400.0}));
}

fn selection(w: &Window) -> Value {
    w.state().window_state()["selection"].clone()
}

fn width_of(w: &Window, id: u32) -> f64 {
    frame_of(w, id).2
}

/// Clicks in the Width box of the pane outside and types `text` in place of what it holds, with no Enter.
fn type_a_width(w: &mut Window, desktop: &Desktop, text: &str) {
    desktop.click_on(w, PANE, "pane.size.width");
    desktop.key(w, PANE, Key::A, ctrl());
    desktop.text(w, PANE, text);
}

/// Clicks on a place of the pane outside that holds nothing.
fn click_beside_the_controls(w: &mut Window, desktop: &Desktop) {
    let title = w.state().element("pane.size_position.title").expect("the title is drawn").rect;
    desktop.click(w, PANE, title.center());
}

#[test]
fn shortcuts_work_with_the_pane_in_front_and_plain_keys_leave_the_drawing_alone() {
    let (mut w, desktop, id) = a_shape_and_a_pane_outside();
    click_beside_the_controls(&mut w, &desktop);
    let before = frame_of(&w, id);
    for plain in [Key::Delete, Key::Backspace, Key::ArrowRight, Key::Escape] {
        desktop.key(&mut w, PANE, plain, Modifiers::NONE);
    }
    desktop.text(&mut w, PANE, "a");
    assert_eq!((shape_ids(&w), frame_of(&w, id), selection(&w)), (vec![id], before, json!([id])), "neither moved, deleted nor let go of");
    desktop.key(&mut w, PANE, Key::D, ctrl());
    assert_eq!(shape_ids(&w).len(), 2, "Ctrl+D duplicates the shape");
    desktop.key(&mut w, PANE, Key::Z, ctrl());
    assert_eq!(shape_ids(&w), [id], "and Ctrl+Z takes the copy back");
    // In the program's window the plain keys are the drawing's.
    run_command(&mut w, "edit.select", json!({"ids": [id]}));
    key(&mut w, Key::Delete, Modifiers::NONE);
    assert!(shape_ids(&w).is_empty());
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_text_box_outside_keeps_its_keys() {
    let (mut w, desktop, id) = a_shape_and_a_pane_outside();
    let before = frame_of(&w, id);
    type_a_width(&mut w, &desktop, "7 in");
    // Delete, the arrows and Ctrl+D are the box's or nobody's: the shape stays, and stays alone.
    for (pressed, held) in [(Key::Delete, Modifiers::NONE), (Key::ArrowLeft, Modifiers::NONE), (Key::D, ctrl())] {
        desktop.key(&mut w, PANE, pressed, held);
    }
    assert_eq!((shape_ids(&w), frame_of(&w, id)), (vec![id], before));
    // Escape is the box's: the value is not sent, and the selection stays. The next one is nobody's.
    desktop.key(&mut w, PANE, Key::Escape, Modifiers::NONE);
    assert_eq!((frame_of(&w, id), selection(&w)), (before, json!([id])));
    desktop.key(&mut w, PANE, Key::Escape, Modifiers::NONE);
    assert_eq!(selection(&w), json!([id]));
}

#[test]
fn a_value_typed_outside_is_sent_by_enter_and_by_a_click_beside_the_box() {
    let (mut w, desktop, id) = a_shape_and_a_pane_outside();
    type_a_width(&mut w, &desktop, "3 in");
    assert!((width_of(&w, id) - 3.0).abs() > 0.1, "not before the box is left");
    desktop.key(&mut w, PANE, Key::Enter, Modifiers::NONE);
    assert!((width_of(&w, id) - 3.0).abs() < 1e-6, "{}", width_of(&w, id));
    type_a_width(&mut w, &desktop, "2 in");
    click_beside_the_controls(&mut w, &desktop);
    assert!((width_of(&w, id) - 2.0).abs() < 1e-6, "{}", width_of(&w, id));
}

#[test]
fn a_press_in_the_program_sends_what_was_typed_outside_before_it_acts() {
    let (mut w, desktop, id) = a_shape_and_a_pane_outside();
    type_a_width(&mut w, &desktop, "3 in");
    let blank = at(&w, 7.5, 2.0);
    move_to(&mut w, blank);
    move_to(&mut w, blank);
    button(&mut w, blank, true);
    assert!((width_of(&w, id) - 3.0).abs() < 1e-6, "sent to the shape it was typed for: {}", width_of(&w, id));
    button(&mut w, blank, false);
    w.rest();
    assert_eq!(selection(&w), json!([]), "and the click did its own work");
    // The box has let go of the keyboard: the keys of the program's window are the drawing's.
    let shape = at(&w, 4.0, 5.0);
    click(&mut w, shape);
    w.rest();
    key(&mut w, Key::Delete, Modifiers::NONE);
    assert!(shape_ids(&w).is_empty());
}

#[test]
fn a_dialog_that_takes_the_pane_away_sends_what_was_typed() {
    let (mut w, desktop, id) = a_shape_and_a_pane_outside();
    send_out(&mut w, 400.0);
    type_a_width(&mut w, &desktop, "3 in");
    run_command(&mut w, "window.pageSetup", json!({"tab": "Page Size"}));
    assert!(!desktop.shows(&w, PANE));
    assert!((width_of(&w, id) - 3.0).abs() < 1e-6, "the text is kept, as a value of the shape: {}", width_of(&w, id));
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(desktop.shows(&w, PANE));
    assert_eq!(w.state().pane_field_text("pane.size.width").map(|text| text.starts_with('3')), Some(true));
}

#[test]
fn a_dialog_that_leaves_the_pane_sends_what_was_typed_and_has_the_keys() {
    let (mut w, desktop, id) = a_shape_and_a_pane_outside();
    type_a_width(&mut w, &desktop, "3 in");
    run_command(&mut w, "window.pageSetup", json!({"tab": "Page Size"}));
    assert!(desktop.shows(&w, PANE) && (width_of(&w, id) - 3.0).abs() < 1e-6, "sent as from a docked pane: {}", width_of(&w, id));
    // The keys are the dialog's meanwhile, whichever window is in front.
    desktop.text(&mut w, PANE, "9");
    desktop.key(&mut w, PANE, Key::Escape, Modifiers::NONE);
    assert!(!w.state().is_modal_open(), "Escape closed the dialog");
    desktop.key(&mut w, PANE, Key::Enter, Modifiers::NONE);
    assert!((width_of(&w, id) - 3.0).abs() < 1e-6, "the 9 was not the box's: {}", width_of(&w, id));
}

#[test]
fn a_dialog_closes_an_open_menu_of_a_pane_outside() {
    let (mut w, desktop, _) = a_shape_and_a_pane_outside();
    desktop.click_on(&mut w, PANE, "pane.size_position.menu");
    assert!(w.state().element("pane.menu.dock").is_some());
    run_command(&mut w, "window.pageSetup", json!({"tab": "Page Size"}));
    assert!(desktop.shows(&w, PANE) && w.state().element("pane.menu.dock").is_none(), "under the cover of a pane beside the program's window");
    key(&mut w, Key::Escape, Modifiers::NONE);
    // The pane that the dialog takes away.
    send_out(&mut w, 400.0);
    desktop.click_on(&mut w, PANE, "pane.size_position.menu");
    assert!(w.state().element("pane.menu.dock").is_some());
    run_command(&mut w, "window.pageSetup", json!({"tab": "Page Size"}));
    assert!(!desktop.shows(&w, PANE));
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(desktop.shows(&w, PANE) && w.state().element("pane.menu.dock").is_none(), "the pane is back, and its menu is closed");
}

#[test]
fn a_press_in_one_window_closes_the_menu_of_the_other() {
    let (mut w, desktop, _) = a_shape_and_a_pane_outside();
    desktop.click_on(&mut w, PANE, "pane.size_position.menu");
    assert!(w.state().element("pane.menu.dock").is_some());
    let blank = at(&w, 7.5, 2.0);
    click(&mut w, blank);
    w.rest();
    assert!(w.state().element("pane.menu.dock").is_none());
}

#[test]
fn f6_goes_to_a_pane_outside_and_back() {
    let (mut w, desktop, _) = a_shape_and_a_pane_outside();
    desktop.asked(PANE);
    // Into the Shapes window first, then to the menu button of the pane, whose window comes to the front.
    key(&mut w, Key::F6, Modifiers::NONE);
    key(&mut w, Key::F6, Modifiers::NONE);
    assert!(desktop.asked(PANE).contains(&ViewportCommand::Focus));
    desktop.key(&mut w, PANE, Key::Space, Modifiers::ALT);
    assert!(w.state().element("pane.menu.dock").is_some(), "Alt+Space opens the menu there");
    desktop.key(&mut w, PANE, Key::Escape, Modifiers::NONE);
    assert!(w.state().element("pane.menu.dock").is_none());
    // The last pane: F6 gives the keyboard back to the drawing, and the program's window comes to the front.
    let mut seen = Vec::new();
    for pressed in [true, false] {
        desktop.input(&mut w, PANE, egui::Event::Key { key: Key::F6, physical_key: None, pressed, repeat: false, modifiers: Modifiers::NONE });
        seen.extend(commands(&w));
    }
    w.step();
    seen.extend(commands(&w));
    assert!(seen.contains(&ViewportCommand::Focus), "{seen:?}");
    w.rest();
    key(&mut w, Key::Delete, Modifiers::NONE);
    assert!(shape_ids(&w).is_empty(), "the keys of the program's window are the drawing's");
}

#[test]
fn a_change_made_in_a_pane_outside_is_in_the_recovery_copy() {
    let root = TempDir::new("pane-window-recovery");
    let mut w = start(root.path());
    let desktop = Desktop::under(&mut w, Some(pos2(100.0, 50.0)));
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 2.0, "y": 2.0}));
    let_the_interval_pass(&mut w);
    let id = shape_ids(&w)[0];
    run_command(&mut w, "edit.select", json!({"ids": [id]}));
    send_out(&mut w, 1000.0);
    type_a_width(&mut w, &desktop, "3 in");
    desktop.key(&mut w, PANE, Key::Enter, Modifiers::NONE);
    assert!((width_of(&w, id) - 3.0).abs() < 1e-6);
    let_the_interval_pass(&mut w);
    assert_eq!(copies_on_disk(root.path()), 1);
    // The program ends with no save and no close, the pane still outside: the next start offers the copy with the change in it.
    drop(w);
    let mut next = start(root.path());
    press(&mut next, "recovery.open.0");
    next.rest();
    assert!((width_of(&next, id) - 3.0).abs() < 1e-6, "{}", width_of(&next, id));
}
