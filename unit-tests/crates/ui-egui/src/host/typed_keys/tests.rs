use diacraft_engine::Session;
use egui::{Context, Event, Key, Modifiers, PointerButton, Pos2, RawInput, ViewportEvent, ViewportId, pos2};

use crate::app::DiacraftApp;

fn press(key: Key) -> Event {
    Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE }
}

fn release(key: Key) -> Event {
    Event::Key { key, physical_key: None, pressed: false, repeat: false, modifiers: Modifiers::NONE }
}

fn letters(text: &str) -> Event {
    Event::Text(text.to_owned())
}

fn moved() -> Event {
    Event::PointerMoved(pos2(1.0, 1.0))
}

fn app() -> DiacraftApp {
    DiacraftApp::new(Session::new(), None)
}

/// What the frame is given of `events`.
fn given(app: &mut DiacraftApp, ctx: &Context, events: Vec<Event>) -> Vec<Event> {
    let mut input = RawInput { events, ..RawInput::default() };
    app.hold_typed_keys(ctx, &mut input);
    input.events
}

/// Keys that waited for a frame after the one in which they were cut: the context has run no pass, so the cut is told apart by another number.
fn wait(app: &mut DiacraftApp, events: Vec<Event>) {
    let keys = &mut app.ui.input_split.typed;
    keys.held = events;
    keys.cut_at = (u64::MAX, 0);
}

#[test]
fn with_no_box_open_nothing_waits() {
    let (mut app, ctx) = (app(), Context::default());
    let press_at = Event::PointerButton { pos: Pos2::ZERO, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE };
    let all = vec![letters("a"), press(Key::Tab), letters("b"), press(Key::Escape), press_at];
    assert_eq!(given(&mut app, &ctx, all.clone()), all);
    assert!(!app.ui.input_split.waiting());
}

#[test]
fn keys_that_wait_go_a_stroke_a_frame_with_no_box_and_a_move_goes_at_once() {
    let (mut app, ctx) = (app(), Context::default());
    wait(&mut app, vec![press(Key::B), letters("b"), release(Key::B), press(Key::Tab), release(Key::Tab)]);
    assert_eq!(given(&mut app, &ctx, vec![moved()]), [press(Key::B), letters("b"), release(Key::B), moved()]);
    assert_eq!(app.ui.input_split.typed.held, [press(Key::Tab), release(Key::Tab)]);
    app.ui.input_split.typed.cut_at = (u64::MAX, 0);
    assert_eq!(given(&mut app, &ctx, Vec::new()), [press(Key::Tab), release(Key::Tab)]);
    assert!(!app.ui.input_split.waiting());
}

#[test]
fn keys_of_the_control_channel_that_waited_are_read_under_the_roots() {
    let (mut app, ctx) = (app(), Context::default());
    wait(&mut app, vec![letters("x")]);
    app.ui.input_split.typed.confined = true;
    assert_eq!(given(&mut app, &ctx, Vec::new()), [letters("x")]);
    assert!(app.synthetic_frame);
}

#[test]
fn a_close_waits_for_the_keys_and_is_given_back_after_them() {
    let (mut app, ctx) = (app(), Context::default());
    wait(&mut app, vec![letters("x"), press(Key::Tab)]);
    let mut input = RawInput::default();
    input.viewports.entry(ViewportId::ROOT).or_default().events.push(ViewportEvent::Close);
    app.hold_typed_keys(&ctx, &mut input);
    assert!(!input.viewport().close_requested(), "held back: a key still waits");
    app.ui.input_split.typed.cut_at = (u64::MAX, 0);
    let mut input = RawInput::default();
    app.hold_typed_keys(&ctx, &mut input);
    assert!(!input.viewport().close_requested(), "held back: the last key is read by this frame");
    app.ui.input_split.typed.cut_at = (u64::MAX, 0);
    let mut input = RawInput::default();
    app.hold_typed_keys(&ctx, &mut input);
    assert!(input.viewport().close_requested());
    assert!(!app.ui.input_split.waiting());
}

#[test]
fn a_close_that_no_pass_reads_waits_for_nothing() {
    let (mut app, ctx) = (app(), Context::default());
    // The pass number is the one of the last cut: the window is not on the screen.
    app.ui.input_split.typed.held = vec![letters("x")];
    app.ui.input_split.typed.cut_at = (ctx.cumulative_pass_nr(), 0);
    let mut input = RawInput::default();
    input.viewports.entry(ViewportId::ROOT).or_default().events.push(ViewportEvent::Close);
    app.hold_typed_keys(&ctx, &mut input);
    assert!(input.viewport().close_requested());
}
