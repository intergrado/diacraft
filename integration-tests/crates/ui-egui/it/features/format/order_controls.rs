//! Bring to Front, Send to Back and their neighbours in the window: what a press on the face, a row of the menu and a key do, and when they wait.

use egui::Key;

use super::formatting::{CTRL_SHIFT, WIDE, enabled, hit, three};
use crate::edit::text::editing::{click_at, edit_window, key, shape_ids};
use crate::support::Rest;

/// Bring to Front and Send to Back, from their faces, their menus and their keys.
#[test]
fn bring_to_front_and_send_to_back_reorder_the_page() {
    let (mut w, ids) = three();
    click_at(&mut w, 3.0, 6.0);
    key(&mut w, Key::F, CTRL_SHIFT);
    assert_eq!(shape_ids(&w), [ids[1], ids[2], ids[0]], "Ctrl+Shift+F");
    key(&mut w, Key::B, CTRL_SHIFT);
    assert_eq!(shape_ids(&w), ids, "Ctrl+Shift+B");
    hit(&mut w, "ribbon.Home.ObjectBringToFrontMenu.main");
    assert_eq!(shape_ids(&w), [ids[1], ids[2], ids[0]], "a press on the face brings to the front at once");
    hit(&mut w, "ribbon.Home.ObjectSendToBackMenu.main");
    assert_eq!(shape_ids(&w), ids, "a press on the face sends to the back at once");
    hit(&mut w, "ribbon.Home.ObjectBringToFrontMenu.menu");
    let forward = w.state().element("menu.ObjectBringForward").expect("Bring Forward").rect.center().y;
    let front = w.state().element("menu.ObjectBringToFront").expect("Bring to Front").rect.center().y;
    assert!(forward < front, "Bring Forward stands above Bring to Front");
    hit(&mut w, "menu.ObjectBringForward");
    assert_eq!(shape_ids(&w), [ids[1], ids[0], ids[2]], "one place forward");
    hit(&mut w, "ribbon.Home.ObjectSendToBackMenu.menu");
    let backward = w.state().element("menu.ObjectSendBackward").expect("Send Backward").rect.center().y;
    let back = w.state().element("menu.ObjectSendToBack").expect("Send to Back").rect.center().y;
    assert!(backward < back, "Send Backward stands above Send to Back");
    hit(&mut w, "menu.ObjectSendToBack");
    assert_eq!(shape_ids(&w), ids, "to the back");
}

/// Bring to Front and its three neighbours wait while no shape is left to pass: one of two is live, one alone and all of them are grey.
#[test]
fn the_order_controls_wait_for_a_shape_left_to_pass() {
    let (mut w, ids) = three();
    assert_eq!(w.state().command_enabled("arrange.order"), Ok(()), "one of three");
    assert!(enabled(&w, "ObjectBringToFrontMenu") && enabled(&w, "ObjectSendToBackMenu"));
    w.state_mut().select(&ids);
    w.rest();
    let none_left = "no other shape stands beside the shapes selected on this page or in this group".to_owned();
    assert_eq!(w.state().command_enabled("arrange.order"), Err(none_left.clone()), "all shapes selected");
    assert!(!enabled(&w, "ObjectBringToFrontMenu") && !enabled(&w, "ObjectSendToBackMenu"));
    let mut lone = edit_window(WIDE);
    let id = crate::edit::text::editing::legacy_drop(&mut lone, "rectangle", 3.0, 6.0);
    lone.state_mut().select(&[id]);
    lone.rest();
    assert_eq!(lone.state().command_enabled("arrange.order"), Err(none_left), "one shape alone");
    assert!(!enabled(&lone, "ObjectBringToFrontMenu") && !enabled(&lone, "ObjectSendToBackMenu"));
    assert_eq!(w.state().ui_panics() + lone.state().ui_panics(), 0);
}
