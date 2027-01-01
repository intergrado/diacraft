//! What a screen reader is told of the panes: the title of each as a heading, a pane that opens or closes said by a live region, and the keyboard, which a pane opened from the keyboard
//! takes to its title and a pane opened in any other way leaves where it is.

use diacraft_ui_egui::Pane;
use egui::accesskit::{Live, Role};
use egui::{Key, Modifiers};
use egui_kittest::kittest::{By, NodeT, Queryable};
use serde_json::json;

use super::panes::click_on;
use crate::edit::text::editing::{edit_window, edit_window_with, key, shape_ids};
use crate::ribbon::keytips::{alt_tap, typed, with_shapes};
use crate::support::{Rest, Window, press, run_command};

const SIZE: [f32; 2] = [1280.0, 900.0];

/// The headings whose name begins with the title of `pane`: each name with its level.
fn headings(w: &Window, pane: Pane) -> Vec<(String, Option<usize>)> {
    w.query_all(By::new().role(Role::Heading))
        .map(|node| (node.accesskit_node().label().unwrap_or_default(), node.accesskit_node().level()))
        .filter(|(name, _)| name.starts_with(pane.title()))
        .collect()
}

/// What the live region of the panes says; "" while it has said nothing. A frame without it says "(no live region)".
fn said(w: &Window) -> String {
    let nodes: Vec<(Live, String)> = w
        .query_all(By::new().role(Role::Status))
        .filter(|node| node.accesskit_node().author_id() == Some("window.panes"))
        .map(|node| (node.accesskit_node().live(), node.accesskit_node().label().unwrap_or_default()))
        .collect();
    match nodes.as_slice() {
        [(live, words)] => {
            assert_eq!(*live, Live::Polite, "it waits for what is being said");
            words.clone()
        }
        [] => "(no live region)".to_owned(),
        more => panic!("one live region tells of the panes: {more:?}"),
    }
}

/// The role and the name of what has the keyboard, if anything has.
fn keyboard(w: &Window) -> Option<(Role, String)> {
    let mut focused = w.query_all(By::new().predicate(|node| node.is_focused()));
    focused.next().map(|node| (node.accesskit_node().role(), node.accesskit_node().label().unwrap_or_default()))
}

/// The master of the drawing in a window of its own, in front.
fn in_a_master(w: &mut Window) {
    let made = w.state_mut().execute("master.new", &json!({})).unwrap();
    run_command(w, "master.edit", json!({"master": made["id"]}));
}

fn is_open(w: &Window, pane: Pane) -> bool {
    w.state().pane_open(pane)
}

#[test]
fn each_pane_that_opens_has_its_title_as_one_heading_and_is_said_to_open_and_close() {
    for pane in Pane::ALL {
        let mut w = edit_window(SIZE);
        // The Master Explorer is open only while a master's window is in front.
        if pane.word() == "master_explorer" {
            in_a_master(&mut w);
        }
        assert!(headings(&w, pane).is_empty(), "{pane:?} is closed");
        run_command(&mut w, "window.pane", json!({"pane": pane.word(), "shown": true}));
        w.rest();
        let found = headings(&w, pane);
        assert!(matches!(found.as_slice(), [(_, Some(2))]), "{pane:?} has one heading, of level 2: {found:?}");
        assert_eq!(said(&w), format!("{} pane open", pane.title()));
        assert_eq!(keyboard(&w), None, "a pane that a program opens takes no keyboard");
        run_command(&mut w, "window.pane", json!({"pane": pane.word(), "shown": false}));
        w.rest();
        assert!(headings(&w, pane).is_empty(), "{pane:?} is closed again");
        assert_eq!(said(&w), format!("{} pane closed", pane.title()));
        assert_eq!(w.state().ui_panics(), 0);
    }
}

/// KeyTips (Alt, W, V, O) open Size & Position: its title has the keyboard. Escape gives it back to the drawing, with the shape still selected and the pane open.
#[test]
fn a_pane_opened_from_the_keyboard_takes_it_to_its_title_and_escape_gives_it_back() {
    let (mut w, ids) = with_shapes();
    alt_tap(&mut w);
    typed(&mut w, Key::W, "w");
    typed(&mut w, Key::V, "v");
    typed(&mut w, Key::O, "o");
    assert!(is_open(&w, Pane::SizePosition), "the keys opened the pane");
    let (role, name) = keyboard(&w).expect("the pane has the keyboard");
    assert_eq!(role, Role::Heading);
    assert!(name.starts_with("Size & Position"), "{name}");
    let selected = [*ids.last().unwrap()];
    assert_eq!(w.state().selection(), selected);
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert_eq!(keyboard(&w), None, "Escape gives the keyboard back to the drawing");
    assert_eq!(w.state().selection(), selected, "and is no Escape of the drawing's");
    assert!(is_open(&w, Pane::SizePosition), "nor of the pane's");
    // The next Escape is the drawing's.
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(w.state().selection().is_empty());
}

/// F3, a key of its own, opens Format Shape in the same way, and the pane that is open already takes nothing.
#[test]
fn a_shortcut_key_opens_a_pane_with_the_keyboard_on_its_title() {
    let (mut w, _) = with_shapes();
    key(&mut w, Key::F3, Modifiers::NONE);
    assert_eq!(keyboard(&w), Some((Role::Heading, "Format Shape".to_owned())));
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert_eq!(keyboard(&w), None);
    key(&mut w, Key::F3, Modifiers::NONE);
    assert_eq!(keyboard(&w), None, "nothing opened");
}

/// The mouse: the drawing keeps the keyboard, and the live region says what opened and what closed.
#[test]
fn a_pane_opened_with_the_mouse_leaves_the_keyboard_and_is_said() {
    let mut w = edit_window(SIZE);
    assert_eq!(said(&w), "", "nothing has opened");
    run_command(&mut w, "window.tab", json!({"tab": "View"}));
    press(&mut w, "ribbon.View.TaskPanesMenu");
    click_on(&mut w, "menu.SizeAndPositionWindow");
    assert!(is_open(&w, Pane::SizePosition));
    assert_eq!(said(&w), "Size & Position pane open");
    assert!(!matches!(keyboard(&w), Some((Role::Heading, _))), "{:?}", keyboard(&w));
    click_on(&mut w, "pane.size_position.close");
    assert_eq!(said(&w), "Size & Position pane closed");
}

/// A pane that is there from the first frame is no news.
#[test]
fn a_pane_open_at_the_start_says_nothing() {
    let w = edit_window_with(SIZE, |mut app| {
        app.execute("window.pane", &json!({"pane": "pan_zoom", "shown": true})).unwrap();
        app
    });
    assert!(is_open(&w, Pane::PanZoom));
    assert_eq!(headings(&w, Pane::PanZoom).len(), 1);
    assert_eq!(said(&w), "");
}

/// New Comment from the keyboard opens the Comments pane to type in: the box has the keyboard, and the title does not take it.
#[test]
fn a_box_that_a_key_opened_the_pane_for_keeps_the_keyboard() {
    let (mut w, _) = with_shapes();
    run_command(&mut w, "window.tab", json!({"tab": "Review"}));
    w.rest();
    w.get_by_role_and_label(Role::Button, "New Comment").focus();
    w.rest();
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert!(is_open(&w, Pane::Comments));
    let (role, name) = keyboard(&w).expect("the box has the keyboard");
    assert!(matches!(role, Role::TextInput | Role::MultilineTextInput), "{role:?} {name}");
    assert_eq!(said(&w), "Comments pane open");
}

/// The text of a shape being typed keeps the keyboard when a key opens a pane.
#[test]
fn a_shapes_text_being_typed_keeps_the_keyboard() {
    let (mut w, _) = with_shapes();
    assert!(!shape_ids(&w).is_empty());
    key(&mut w, Key::F2, Modifiers::NONE);
    assert!(w.state().window_state()["editingText"].as_bool().unwrap());
    key(&mut w, Key::F1, Modifiers::NONE);
    assert!(is_open(&w, Pane::Help));
    assert!(w.state().window_state()["editingText"].as_bool().unwrap(), "the text stays open");
    assert_eq!(said(&w), "Help pane open");
}

/// F1 takes the keyboard to the Help pane's title, where the pane's own keys work; Escape gives it back.
#[test]
fn the_help_pane_has_its_keys_when_f1_opened_it() {
    let (mut w, ids) = with_shapes();
    key(&mut w, Key::F1, Modifiers::NONE);
    assert_eq!(keyboard(&w), Some((Role::Heading, "Help".to_owned())));
    assert_eq!(w.state().window_state()["help"]["keys"], true);
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert_eq!((keyboard(&w), w.state().window_state()["help"]["keys"].as_bool()), (None, Some(false)));
    assert_eq!(w.state().selection(), [*ids.last().unwrap()]);
}
