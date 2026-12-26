use diacraft_engine::Session;
use egui::{Context, Event, Key, Modifiers, PointerButton, Pos2, RawInput, pos2};

use super::InputSplit;
use crate::app::DiacraftApp;

/// How far a pointer may go and still click, in points.
const CLICK: f32 = 6.0;

fn moved(x: f32) -> Event {
    Event::PointerMoved(pos2(x, 0.0))
}

fn pressed(x: f32) -> Event {
    button(x, true)
}

fn released(x: f32) -> Event {
    button(x, false)
}

fn button(x: f32, pressed: bool) -> Event {
    Event::PointerButton { pos: Pos2::new(x, 0.0), button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE }
}

fn delete_key() -> Event {
    Event::Key { key: Key::Delete, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE }
}

/// What each frame is given when `events` arrive at once and nothing more follows.
fn frames(events: Vec<Event>) -> Vec<Vec<Event>> {
    let mut split = InputSplit::default();
    let mut input = events;
    let mut given = Vec::new();
    for pass in 0..64 {
        split.cut(pass, CLICK, false, &mut input);
        given.push(std::mem::take(&mut input));
        if !split.waiting() {
            break;
        }
    }
    given
}

#[test]
fn a_press_the_moves_and_the_release_are_a_frame_each() {
    let given = frames(vec![moved(0.0), pressed(0.0), moved(10.0), moved(20.0), released(20.0)]);
    assert_eq!(given, [vec![moved(0.0), pressed(0.0)], vec![moved(10.0), moved(20.0)], vec![released(20.0)]]);
}

#[test]
fn a_click_is_one_frame_with_or_without_a_small_move() {
    let still = vec![moved(0.0), pressed(0.0), released(0.0)];
    assert_eq!(frames(still.clone()), [still]);
    let jitter = vec![pressed(0.0), moved(3.0), released(3.0)];
    assert_eq!(frames(jitter.clone()), [jitter]);
}

#[test]
fn what_comes_after_the_release_waits_for_it() {
    let given = frames(vec![pressed(0.0), moved(20.0), released(20.0), delete_key()]);
    assert_eq!(given, [vec![pressed(0.0)], vec![moved(20.0)], vec![released(20.0)], vec![delete_key()]]);
}

#[test]
fn two_drags_are_given_one_after_the_other_in_order() {
    let given = frames(vec![pressed(0.0), moved(20.0), released(20.0), moved(40.0), pressed(40.0), moved(60.0), released(60.0)]);
    assert_eq!(
        given,
        [vec![pressed(0.0)], vec![moved(20.0)], vec![released(20.0)], vec![moved(40.0), pressed(40.0)], vec![moved(60.0)], vec![released(60.0)]]
    );
}

#[test]
fn a_click_before_a_drag_has_a_frame_of_its_own() {
    let given = frames(vec![pressed(0.0), released(0.0), pressed(1.0), moved(30.0), released(30.0)]);
    assert_eq!(given, [vec![pressed(0.0), released(0.0)], vec![pressed(1.0)], vec![moved(30.0)], vec![released(30.0)]]);
}

#[test]
fn a_drag_of_a_press_of_an_earlier_frame_is_left_as_it_comes() {
    let held_down = vec![moved(10.0), moved(20.0), released(20.0)];
    assert_eq!(frames(held_down.clone()), [held_down]);
}

#[test]
fn a_window_that_loses_the_focus_gives_out_what_waits() {
    let mut split = InputSplit::default();
    let mut input = vec![pressed(0.0), moved(20.0), released(20.0)];
    split.cut(0, CLICK, false, &mut input);
    assert!(split.waiting());
    let mut input = vec![Event::WindowFocused(false)];
    split.cut(1, CLICK, false, &mut input);
    assert_eq!(input, [moved(20.0), released(20.0), Event::WindowFocused(false)]);
    assert!(!split.waiting());
}

#[test]
fn input_that_no_pass_read_keeps_its_order() {
    let mut split = InputSplit::default();
    let mut input = vec![pressed(0.0), moved(20.0), released(20.0)];
    split.cut(5, CLICK, false, &mut input);
    assert_eq!(input, [pressed(0.0)]);
    // The same pass number: what was given is handed back with what is new behind it.
    input.push(delete_key());
    split.cut(5, CLICK, false, &mut input);
    assert_eq!(input, [pressed(0.0)], "nothing more is given until a pass has read the press");
    input.clear();
    split.cut(6, CLICK, false, &mut input);
    assert_eq!(input, [moved(20.0)]);
    input.clear();
    split.cut(7, CLICK, false, &mut input);
    assert_eq!(input, [released(20.0)]);
    input.clear();
    split.cut(8, CLICK, false, &mut input);
    assert_eq!(input, [delete_key()]);
    assert!(!split.waiting());
}

#[test]
fn a_flood_of_input_is_given_as_it_comes() {
    let mut flood = vec![pressed(0.0), moved(20.0), released(20.0)];
    flood.extend(std::iter::repeat_with(delete_key).take(super::MAX_HELD));
    let all = flood.clone();
    assert_eq!(frames(flood), [all]);
}

#[test]
fn input_of_the_control_channel_that_no_pass_read_waits_for_nothing() {
    // The channel's key waits for no later frame, where it would be read outside the automation roots: an input handed back with it is given whole.
    let mut app = DiacraftApp::new(Session::new(), None);
    let ctx = Context::default();
    app.synthetic.push(delete_key());
    let mut input = RawInput { events: vec![pressed(0.0), moved(20.0), released(20.0)], ..RawInput::default() };

    app.frame_input(&ctx, &mut input);
    assert_eq!(input.events, [pressed(0.0), delete_key()]);
    app.frame_input(&ctx, &mut input);

    assert!(app.synthetic_frame, "the input handed back is still the channel's");
    assert_eq!(input.events, [pressed(0.0), moved(20.0), released(20.0), delete_key()]);
    assert!(!app.ui.input_split.waiting());
}
