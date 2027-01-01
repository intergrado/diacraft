//! What holds a folded pane open, and the ways to open it without a mouse: the keyboard, a list, a text that was not sent, F6, a finger and a command.

use std::time::Duration;

use egui::{Key, Modifiers, vec2};
use serde_json::{Value, json};

use super::{SIZE, click_on, dock, docked_at, drawing, drawn, hold, inside_the_edge, let_go, open, panes_at, rect_of, state};
use crate::canvas::touch::{Hand, settle};
use crate::edit::text::editing::{at, drag_tile_to, edit_window, frame_of, key, shape_ids, type_text};
use crate::files::saving::ctrl;
use crate::support::{Rest, Window, button, click, move_to, run_command};

fn hide(w: &mut Window, pane: &str) {
    run_command(w, "window.paneAutoHide", json!({"pane": pane, "on": true}));
}

fn pass(w: &mut Window, ms: u64) {
    w.advance(Duration::from_millis(ms));
    for _ in 0..3 {
        w.step();
    }
}

fn unfolded(w: &Window) -> Value {
    state(w, "paneUnfolded")
}

/// The pointer in the middle of the drawing, clear of a pane that is open at its side.
fn away(w: &mut Window) {
    let at = drawing(w).left_center() + vec2(60.0, 0.0);
    for _ in 0..3 {
        move_to(w, at);
    }
}

/// A text being typed in the pane and the pointer away for 5 s. The text is sent when it is done, and then the pane folds.
#[test]
fn a_pane_with_a_text_being_typed_stays() {
    let mut w = edit_window(SIZE);
    drag_tile_to(&mut w, "Rectangle", 4.0, 5.0);
    let id = shape_ids(&w)[0];
    open(&mut w, "size_position");
    hide(&mut w, "size_position");
    click_on(&mut w, "panes.strip.size_position");
    click_on(&mut w, "pane.size.width");
    key(&mut w, Key::A, ctrl());
    type_text(&mut w, "2.5 in");
    away(&mut w);
    pass(&mut w, 5000);
    assert_eq!(unfolded(&w), json!("size_position"), "the text is not sent yet");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert!((frame_of(&w, id).2 - 2.5).abs() < 1e-6);
    key(&mut w, Key::Escape, Modifiers::NONE);
    pass(&mut w, 100);
    pass(&mut w, 800);
    assert_eq!(unfolded(&w), Value::Null, "nothing holds it any more");
}

#[test]
fn a_pane_with_a_list_open_stays() {
    let mut w = docked_at("right");
    hide(&mut w, "size_position");
    click_on(&mut w, "panes.strip.size_position");
    click_on(&mut w, "pane.size_position.menu");
    assert!(drawn(&w, "pane.menu.float"));
    away(&mut w);
    pass(&mut w, 5000);
    assert_eq!(unfolded(&w), json!("size_position"), "its menu is open");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(!drawn(&w, "pane.menu.float"));
    pass(&mut w, 100);
    pass(&mut w, 800);
    assert_eq!(unfolded(&w), Value::Null);
}

/// A comment that is typed and not posted holds the Comments pane open.
#[test]
fn a_comment_that_is_not_posted_holds_its_pane() {
    let mut w = edit_window(SIZE);
    open(&mut w, "comments");
    hide(&mut w, "comments");
    run_command(&mut w, "window.newComment", json!({}));
    assert_eq!(unfolded(&w), json!("comments"), "the command shows the pane");
    type_text(&mut w, "A word");
    away(&mut w);
    let on_the_page = drawing(&w).left_center() + vec2(60.0, 0.0);
    click(&mut w, on_the_page);
    pass(&mut w, 5000);
    assert_eq!(unfolded(&w), json!("comments"));
}

/// F6 reaches a folded pane and opens it, with the keyboard on its menu button, and goes on to the next and back to the drawing.
#[test]
fn f6_opens_a_folded_pane_and_goes_on() {
    let mut w = edit_window(SIZE);
    for pane in ["size_position", "pan_zoom"] {
        open(&mut w, pane);
        hide(&mut w, pane);
    }
    away(&mut w);
    key(&mut w, Key::F6, Modifiers::NONE);
    assert!(!state(&w, "shapesFocus").is_null(), "the Shapes window first");
    key(&mut w, Key::F6, Modifiers::NONE);
    assert_eq!(unfolded(&w), json!("size_position"));
    pass(&mut w, 5000);
    assert_eq!(unfolded(&w), json!("size_position"), "it has the keyboard");
    key(&mut w, Key::F6, Modifiers::NONE);
    assert_eq!(unfolded(&w), json!("pan_zoom"));
    key(&mut w, Key::F6, Modifiers::NONE);
    assert!(w.ctx.memory(|m| m.focused()).is_none(), "back in the drawing");
    pass(&mut w, 100);
    pass(&mut w, 800);
    assert_eq!(unfolded(&w), Value::Null);
    // Alt+Space opens the menu of the pane the keyboard is on.
    key(&mut w, Key::F6, Modifiers::NONE);
    key(&mut w, Key::F6, Modifiers::NONE);
    key(&mut w, Key::Space, Modifiers::ALT);
    assert!(drawn(&w, "pane.menu.float") && unfolded(&w) == json!("size_position"));
}

/// A tap on the strip opens the pane, which stays with no pointer near it until something beside it is tapped.
#[test]
fn a_tap_opens_a_folded_pane_and_a_tap_beside_it_folds_it() {
    let mut w = docked_at("right");
    hide(&mut w, "size_position");
    let strip = rect_of(&w, "panes.strip.size_position").center();
    let mut hand = Hand::new();
    hand.down(&mut w, 1, strip);
    hand.up(&mut w, 1, strip);
    settle(&mut w);
    assert_eq!(unfolded(&w), json!("size_position"));
    pass(&mut w, 60_000);
    assert_eq!(unfolded(&w), json!("size_position"), "a finger that is lifted has not left the pane");
    let page = drawing(&w).left_center() + vec2(60.0, 0.0);
    hand.down(&mut w, 1, page);
    hand.up(&mut w, 1, page);
    settle(&mut w);
    assert_eq!(unfolded(&w), Value::Null);
}

/// A command, a menu or a shortcut that shows a folded pane opens it.
#[test]
fn what_shows_a_pane_opens_it_when_it_is_folded() {
    let mut w = docked_at("top");
    hide(&mut w, "size_position");
    away(&mut w);
    open(&mut w, "size_position");
    assert_eq!(unfolded(&w), json!("size_position"));
    pass(&mut w, 5000);
    assert_eq!(unfolded(&w), json!("size_position"), "it was asked for");
    let page = drawing(&w).left_bottom() + vec2(60.0, -60.0);
    click(&mut w, page);
    w.rest();
    assert_eq!(unfolded(&w), Value::Null, "a press beside it");
    // Closed and opened again it hides as it did.
    run_command(&mut w, "window.pane", json!({"pane": "size_position", "shown": false}));
    assert!(!drawn(&w, "panes.strip.size_position"));
    open(&mut w, "size_position");
    assert_eq!((state(&w, "paneAutoHide"), unfolded(&w)), (json!(["size_position"]), json!("size_position")));
}

/// A button that went down on the page holds nothing of the pane, which folds while a box is dragged there. One that went down in the pane holds it.
#[test]
fn a_drag_on_the_page_does_not_hold_the_pane_open() {
    let mut w = docked_at("top");
    hide(&mut w, "size_position");
    click_on(&mut w, "panes.strip.size_position");
    let page = drawing(&w).left_bottom() + vec2(60.0, -60.0);
    move_to(&mut w, page);
    button(&mut w, page, true);
    move_to(&mut w, page + vec2(40.0, 20.0));
    pass(&mut w, 800);
    assert_eq!(unfolded(&w), Value::Null);
    button(&mut w, page + vec2(40.0, 20.0), false);
    w.rest();
    click_on(&mut w, "panes.strip.size_position");
    let inside = rect_of(&w, "pane.size_position").right_center() - vec2(40.0, 0.0);
    move_to(&mut w, inside);
    button(&mut w, inside, true);
    move_to(&mut w, page);
    pass(&mut w, 800);
    assert_eq!(unfolded(&w), json!("size_position"));
    button(&mut w, page, false);
    pass(&mut w, 0);
    pass(&mut w, 800);
    assert_eq!(unfolded(&w), Value::Null);
}

/// The title of an open folded pane is dragged as any other: it floats, and docks at another side, and hides no more.
#[test]
fn the_title_of_an_open_folded_pane_is_dragged() {
    let mut w = docked_at("right");
    hide(&mut w, "size_position");
    click_on(&mut w, "panes.strip.size_position");
    let to = inside_the_edge(&w, "left", 10.0);
    hold(&mut w, "pane.size_position.title", to);
    let_go(&mut w, to);
    assert_eq!(panes_at(&w, "left"), json!([["size_position"]]));
    assert_eq!((state(&w, "paneAutoHide"), unfolded(&w)), (json!([]), Value::Null));
    assert_eq!(w.state().ui_panics(), 0);
}

/// Under an open folded pane nothing of the drawing is clicked, and a master let go on it goes nowhere.
#[test]
fn an_open_folded_pane_takes_the_pointer() {
    let mut w = edit_window(SIZE);
    dock(&mut w, "pan_zoom", "right");
    hide(&mut w, "pan_zoom");
    click_on(&mut w, "panes.strip.pan_zoom");
    let pane = rect_of(&w, "pane.pan_zoom");
    let blank = pane.center_bottom() - vec2(0.0, 40.0);
    let tile = rect_of(&w, "shapes.tile.Rectangle").center();
    crate::support::drag(&mut w, tile, blank - tile);
    w.rest();
    assert!(shape_ids(&w).is_empty(), "nothing was dropped on the page under the pane");
    let beside = at(&w, 4.0, 5.0);
    assert!(!pane.contains(beside));
    crate::support::drag(&mut w, tile, beside - tile);
    w.rest();
    assert_eq!(shape_ids(&w).len(), 1);
}
