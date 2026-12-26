//! The third tap opens a text, and a browser raises a phone's keyboard only inside the touch that asks for it: the window says so at the finger's press.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use diacraft_proof::{Load, Sources};
use egui::{Key, Modifiers, Pos2, TouchPhase, ViewportId};
use serde_json::json;

use crate::canvas::touch::{Hand, later, one_rectangle, settle, text_box};
use crate::edit::text::editing::{at, edit_window, key};
use crate::support::{Rest, Window, run_command};

/// The third tap is what the browser must know of at the touch: the flag is set for it, and the text field has the input method in the frame the box opens.
#[test]
fn the_lift_that_opens_a_text_is_known_at_the_touch() {
    let (mut w, _) = one_rectangle();
    let flag = w.state().touch_keyboard_flag();
    let on = at(&w, 5.0, 4.0);
    let mut hand = Hand::new();
    for tap in 1..=3 {
        hand.down(&mut w, 1, on);
        assert_eq!(flag.load(Ordering::Relaxed), tap == 3, "tap {tap}");
        hand.up(&mut w, 1, on);
        let mut steps = 0;
        while tap == 3 && !text_box(&w) && steps < 8 {
            w.step();
            steps += 1;
        }
        if tap == 3 {
            assert!(text_box(&w), "the box opens");
            assert!(w.output().platform_output.ime.is_some(), "with the input method asked for in its first frame");
        }
        settle(&mut w);
        later(&mut w, Duration::from_secs(1));
    }
}

/// One finger down and up at `pos`, at once, and a second's pause.
fn tap(w: &mut Window, pos: Pos2) {
    let mut hand = Hand::new();
    hand.down(w, 1, pos);
    hand.up(w, 1, pos);
    settle(w);
    later(w, Duration::from_secs(1));
}

/// A rectangle tapped twice, so that the third tap opens its text: the window, the flag and the place of the tap.
fn a_third_tap_is_next() -> (Window, Arc<AtomicBool>, Pos2) {
    let (mut w, _) = one_rectangle();
    let flag = w.state().touch_keyboard_flag();
    let on = at(&w, 5.0, 4.0);
    tap(&mut w, on);
    tap(&mut w, on);
    (w, flag, on)
}

/// A touch that is lost: the finger does nothing more.
fn lose(w: &mut Window, hand: &mut Hand, id: u64, pos: Pos2) {
    hand.event(w, id, TouchPhase::Cancel, pos);
    settle(w);
}

/// A second finger and a finger held longer than a tap open no text, so the browser is not asked for a keyboard.
#[test]
fn a_second_finger_and_a_hold_ask_for_no_keyboard() {
    let (mut w, flag, on) = a_third_tap_is_next();
    let empty = at(&w, 1.0, 1.0);
    let mut hand = Hand::new();
    hand.down(&mut w, 1, on);
    assert!(flag.load(Ordering::Relaxed), "the third tap would open the text");
    hand.down(&mut w, 2, empty);
    assert!(!flag.load(Ordering::Relaxed), "a second finger");
    lose(&mut w, &mut hand, 2, empty);
    lose(&mut w, &mut hand, 1, on);

    hand.down(&mut w, 1, on);
    assert!(flag.load(Ordering::Relaxed));
    later(&mut w, Duration::from_millis(600));
    assert!(!flag.load(Ordering::Relaxed), "a hold opens the menu, before the finger is lifted");
    lose(&mut w, &mut hand, 1, on);

    hand.down(&mut w, 1, on);
    assert!(flag.load(Ordering::Relaxed), "a plain third tap");
    hand.up(&mut w, 1, on);
    let mut steps = 0;
    while !text_box(&w) && steps < 8 {
        w.step();
        steps += 1;
    }
    assert!(text_box(&w), "the box opens");
    assert!(w.output().platform_output.ime.is_some(), "with the input method asked for in its first frame");
}

/// The window asks for a frame at the end of a tap's time, and no sooner, and takes the flag away in it.
#[test]
fn a_resting_finger_asks_for_a_frame_when_a_tap_becomes_a_hold() {
    let (mut w, flag, on) = a_third_tap_is_next();
    let mut hand = Hand::new();
    hand.down(&mut w, 1, on);
    for _ in 0..4 {
        w.step();
    }
    assert!(flag.load(Ordering::Relaxed));
    let asked = w.output().viewport_output.get(&ViewportId::ROOT).map(|v| v.repaint_delay).unwrap_or_default();
    later(&mut w, Duration::from_millis(600));
    assert!(!flag.load(Ordering::Relaxed), "a hold");
    assert!(asked <= Duration::from_millis(501) && asked > Duration::from_millis(100), "a frame at the end of a tap's time: {asked:?}");
}

/// A finger on a button asks for no keyboard when no text is open for typing, also just after one was.
#[test]
fn a_button_after_a_text_is_closed_asks_for_no_keyboard() {
    let (mut w, flag, on) = a_third_tap_is_next();
    tap(&mut w, on);
    assert!(text_box(&w) && flag.load(Ordering::Relaxed), "the third tap opened the text");
    let bold = w.state().element("ribbon.Home.Bold").expect("the button").rect.center();
    let mut hand = Hand::new();
    hand.down(&mut w, 1, bold);
    assert!(flag.load(Ordering::Relaxed), "the text is open: its keyboard stays");
    lose(&mut w, &mut hand, 1, bold);
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(!text_box(&w), "the text is closed");
    let bold = w.state().element("ribbon.Home.Bold").expect("the button").rect.center();
    hand.down(&mut w, 1, bold);
    assert!(!flag.load(Ordering::Relaxed), "no text to type in");
}

/// A window with a text box holding a word no dictionary has, and the box's place on the screen.
fn a_wrong_word() -> (Window, Pos2) {
    let tag = diacraft_engine::doc::lang::parse("en-US").unwrap();
    Sources::new(Load::Now).register(&tag, b"SET UTF-8\n", b"2\nthe\ncat\n").unwrap();
    let mut w = edit_window([1280.0, 900.0]);
    let page = w.state().session().document().unwrap().pages.get(0).unwrap().id;
    let params = json!({"page": page, "x": 4.0, "y": 4.0, "width": 1.8, "height": 0.6, "text": "teh cat"});
    w.state_mut().execute("text.box", &params).unwrap();
    run_command(&mut w, "edit.select", json!({"ids": []}));
    let on = at(&w, 4.0, 4.0);
    (w, on)
}

/// Draws frames until the box of the Spelling window's word is up: the first frame that has it.
fn open_the_spelling_window(w: &mut Window) {
    w.state_mut().execute("window.spelling", &json!({})).unwrap();
    let mut steps = 0;
    while !text_box(w) && steps < 16 {
        w.step();
        steps += 1;
    }
    assert!(text_box(w), "the Spelling window stops at the word");
}

/// The Spelling window shows the text for reading only, and raises no keyboard.
#[test]
fn the_spelling_window_asks_for_no_keyboard() {
    let (mut w, _) = a_wrong_word();
    let empty = at(&w, 1.0, 1.0);
    tap(&mut w, empty);
    open_the_spelling_window(&mut w);
    assert!(w.output().platform_output.ime.is_none(), "no input method in the reading view's first frame");
}

/// A text that is read in the Spelling window is not one to type in: a button raises no keyboard.
#[test]
fn a_button_of_the_spelling_window_asks_for_no_keyboard() {
    let (mut w, on) = a_wrong_word();
    let flag = w.state().touch_keyboard_flag();
    for _ in 0..3 {
        tap(&mut w, on);
    }
    assert!(text_box(&w) && flag.load(Ordering::Relaxed), "the third tap opened the text");
    open_the_spelling_window(&mut w);
    w.rest();
    let ignore = w.state().element("spelling.ignore").expect("the button").rect.center();
    let mut hand = Hand::new();
    hand.down(&mut w, 1, ignore);
    assert!(!flag.load(Ordering::Relaxed));
}
