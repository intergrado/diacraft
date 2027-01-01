use egui::{Event, Key, Modifiers, Pos2, Rect, Vec2, pos2, vec2};

use super::desk::Desk;
use super::handed::{Handed, KeysFrom};
use super::holder::Holder;
use super::screens::{Screens, listed};
use super::*;
use crate::panes::Pane;
use crate::window::inner_window::Window;

const HD: Vec2 = vec2(1920.0, 1080.0);

fn two_screens() -> Screens {
    Screens::new([Rect::from_min_size(Pos2::ZERO, HD), Rect::from_min_size(pos2(1920.0, 0.0), HD)])
}

fn at(x: f32, y: f32) -> Stand {
    Stand::new(Some(pos2(x, y)), vec2(300.0, 400.0), 1.0)
}

fn key(key: Key, modifiers: Modifiers) -> Event {
    Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers }
}

fn from_box() -> KeysFrom {
    KeysFrom { window: Window::Pane(Pane::SizePosition), in_box: true, focused: None, by_request: false }
}

#[test]
fn a_point_of_the_window_goes_to_the_desktop_and_back() {
    let desk = Desk { corner: pos2(-1920.0, 200.0), unit: 1.5 };
    assert_eq!(desk.to_desk(Pos2::ZERO), pos2(-1920.0, 200.0));
    assert_eq!(desk.to_desk(pos2(100.0, -40.0)), pos2(-1770.0, 140.0), "a point beyond the edge too");
    assert_eq!(desk.to_window(pos2(-1770.0, 140.0)), pos2(100.0, -40.0));
    assert_eq!(desk.rect(vec2(200.0, 100.0)), Rect::from_min_size(pos2(-1920.0, 200.0), vec2(300.0, 150.0)));
}

#[test]
fn a_window_is_reached_by_its_title_on_any_screen() {
    let screens = two_screens();
    assert!(screens.reach(&at(100.0, 100.0)) && screens.reach(&at(3000.0, 900.0)), "on either screen");
    assert!(screens.reach(&at(1800.0, 100.0)), "across both");
    assert!(screens.reach(&at(3800.0, 1060.0)), "as little as 40 by 10 points of the title is enough");
    assert!(!screens.reach(&at(3801.0, 100.0)), "39 points of the title are not");
    assert!(!screens.reach(&at(100.0, -19.0)), "the window shows, but its title does not");
    assert!(!screens.reach(&at(5000.0, 100.0)));
    // On a screen of twice the scale the title is twice as large in pixels, and so is what has to show of it.
    let fine = |x: f32| Stand::new(Some(pos2(x, 100.0)), vec2(300.0, 400.0), 2.0);
    assert!(screens.reach(&fine(3760.0)) && !screens.reach(&fine(3761.0)));
}

#[test]
fn with_no_screens_or_no_place_a_window_is_taken_to_be_reached() {
    assert!(Screens::default().reach(&at(9000.0, 9000.0)));
    assert!(two_screens().reach(&Stand::new(None, vec2(300.0, 400.0), 1.0)));
    let odd = Screens::new([Rect::NOTHING, Rect::from_min_size(Pos2::ZERO, Vec2::ZERO), Rect::from_min_size(pos2(f32::NAN, 0.0), HD)]);
    assert_eq!(odd, Screens::default(), "a screen with no size is none");
}

#[test]
fn a_window_sent_out_finds_room_beside_the_program_or_on_another_screen() {
    let screens = two_screens();
    let size = vec2(300.0, 400.0);
    let program = |x: f32, width: f32| Rect::from_min_size(pos2(x, 100.0), vec2(width, 800.0));
    assert_eq!(screens.room_beside(program(100.0, 1200.0), size), Some(pos2(1312.0, 100.0)), "at the right");
    assert_eq!(screens.room_beside(program(700.0, 1200.0), size), Some(pos2(388.0, 100.0)), "at the left where the right has no room");
    let whole = Rect::from_min_size(Pos2::ZERO, HD);
    assert_eq!(screens.room_beside(whole, size), Some(pos2(1932.0, 12.0)), "on the other screen where the program fills its own");
    let one = Screens::new([whole]);
    assert_eq!(one.room_beside(whole, size), None);
    assert_eq!(Screens::default().room_beside(whole, size), None);
    assert_eq!(screens.room_beside(whole, vec2(300.0, 2000.0)), None, "a window higher than every screen has room on none");
    let low = Rect::from_min_size(pos2(100.0, 900.0), vec2(800.0, 180.0));
    let found = screens.room_beside(low, size).unwrap();
    assert!(whole.contains_rect(Rect::from_min_size(found, size)), "whole on the screen: {found:?}");
}

#[test]
fn a_mac_lists_its_screens_in_pixels_of_each() {
    assert_eq!(listed((3840, -200), (1920, 1080), 1.0), Rect::from_min_size(pos2(3840.0, -200.0), HD));
    assert_eq!(listed((3840, -200), (3840, 2160), 2.0), Rect::from_min_size(pos2(1920.0, -100.0), HD));
}

#[test]
fn a_window_opened_again_is_told_its_place_and_its_size_anew() {
    let stand = Stand { asked: vec2(280.0, 320.0), told: true, ..at(50.0, 60.0) };
    assert_eq!(stand.again(), Stand { asked: vec2(300.0, 400.0), told: false, ..stand }, "the size the person left it at");
    let shown = stand.shown_in(7);
    assert_eq!(shown.shown_in(8), Stand { shown: 8, ..shown }, "shown in every pass it stays as it is");
    assert_eq!(shown.shown_in(9), Stand { shown: 9, ..stand.again() }, "a pass without it closed the window");
    assert_eq!(at(50.0, 60.0).rect(), Some(Rect::from_min_size(pos2(50.0, 60.0), vec2(300.0, 400.0))));
    assert_eq!(Stand::new(None, HD, 1.0).rect(), None);
}

#[test]
fn shortcuts_go_on_and_plain_keys_stay() {
    for holder in [Holder::Nothing, Holder::Control] {
        for given in [
            (Key::Z, Modifiers::COMMAND),
            (Key::S, Modifiers::CTRL),
            (Key::ArrowUp, Modifiers::ALT),
            (Key::F6, Modifiers::NONE),
            (Key::F2, Modifiers::NONE),
        ] {
            assert!(holder.hands_on(&key(given.0, given.1)), "{holder:?} {given:?}");
        }
        assert!(holder.hands_on(&Event::Copy) && holder.hands_on(&Event::Paste("x".to_owned())), "{holder:?}: Ctrl+C and Ctrl+V as egui tells them");
        for kept in [Key::Delete, Key::Backspace, Key::ArrowUp, Key::Escape, Key::Tab, Key::Enter, Key::Space, Key::A] {
            assert!(!holder.hands_on(&key(kept, Modifiers::NONE)), "{holder:?} {kept:?}");
            assert!(!holder.hands_on(&key(kept, Modifiers::SHIFT)), "{holder:?} Shift+{kept:?}");
        }
        assert!(!holder.hands_on(&Event::Text("a".to_owned())) && !holder.hands_on(&Event::PointerMoved(Pos2::ZERO)), "{holder:?}");
    }
    assert!(
        Holder::Nothing.hands_on(&key(Key::F10, Modifiers::SHIFT)) && !Holder::Control.hands_on(&key(Key::F10, Modifiers::SHIFT)),
        "it opens the menu of a control"
    );
}

#[test]
fn every_key_goes_to_a_dialog_of_the_program() {
    for event in [key(Key::Escape, Modifiers::NONE), key(Key::Tab, Modifiers::NONE), key(Key::Z, Modifiers::COMMAND), Event::Text("a".to_owned())] {
        assert!(Holder::Program.hands_on(&event), "{event:?}");
    }
    assert!(!Holder::Program.hands_on(&Event::PointerMoved(Pos2::ZERO)), "the pointer is the window's own");
}

#[test]
fn a_text_box_hands_on_function_keys_and_shortcuts_that_edit_no_text() {
    for kept in [
        (Key::A, Modifiers::NONE),
        (Key::A, Modifiers::COMMAND),
        (Key::Z, Modifiers::COMMAND),
        (Key::V, Modifiers::COMMAND),
        (Key::Delete, Modifiers::NONE),
    ] {
        assert!(!Holder::TextBox.hands_on(&key(kept.0, kept.1)), "{kept:?}");
    }
    for given in [(Key::S, Modifiers::COMMAND), (Key::O, Modifiers::COMMAND), (Key::F1, Modifiers::NONE), (Key::F6, Modifiers::NONE)] {
        assert!(Holder::TextBox.hands_on(&key(given.0, given.1)), "{given:?}");
    }
    assert!(!Holder::TextBox.hands_on(&Event::Paste("x".to_owned())), "a paste is the box's");
}

#[test]
fn keys_handed_on_hold_their_modifiers_for_one_frame() {
    let mut handed = Handed::default();
    let mut events = Vec::new();
    assert_eq!(handed.take(&mut events), None);
    assert!(events.is_empty() && !handed.is_waiting());
    handed.hand(vec![key(Key::S, Modifiers::COMMAND)], from_box());
    assert!(handed.is_waiting());
    assert_eq!(handed.take(&mut events), Some(from_box()));
    assert_eq!(events, vec![Event::ModifiersChanged(Modifiers::COMMAND), key(Key::S, Modifiers::COMMAND)]);
    assert!(handed.is_waiting(), "Ctrl is let go of in the next frame");
    let mut next = vec![Event::PointerGone];
    assert_eq!(handed.take(&mut next), None);
    assert_eq!(next, vec![Event::ModifiersChanged(Modifiers::NONE), Event::PointerGone]);
    assert!(!handed.is_waiting());
}
