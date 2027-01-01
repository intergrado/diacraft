use std::cell::RefCell;

use egui::{RawInput, ViewportId};

use super::*;
use crate::window::clock::Clock;

/// The commands of a frame that asks the window for nothing.
const NOTHING: [ViewportCommand; 0] = [];

/// A window that writes down the tokens it is activated with.
#[derive(Default)]
struct Tokens(RefCell<Vec<String>>);

impl Activation for Tokens {
    fn activate(&self, token: String) {
        self.0.borrow_mut().push(token);
    }
}

/// One frame of a window that has the focus or not and is minimised or not, with `what` done in it. -> the commands it sent to the window.
fn frame(ctx: &Context, focused: bool, minimized: bool, mut what: impl FnMut(&Context)) -> Vec<ViewportCommand> {
    let mut input = RawInput::default();
    let root = input.viewports.entry(ViewportId::ROOT).or_default();
    (root.focused, root.minimized) = (Some(focused), Some(minimized));
    let mut output = ctx.run_ui(input, |ui| what(&ui.ctx().clone()));
    output.textures_delta.clear();
    output.viewport_output.get(&ViewportId::ROOT).map(|root| root.commands.clone()).unwrap_or_default()
}

/// A context past its first frame, in which egui itself sends the window its theme.
fn a_context() -> Context {
    let ctx = Context::default();
    frame(&ctx, false, false, |_| {});
    ctx
}

fn an_app() -> (DiacraftApp, Clock) {
    let clock = Clock::manual();
    (DiacraftApp::new(diacraft_engine::Session::new(), None).with_clock(clock.clone()), clock)
}

/// The frame that begins the way, of a window that has no focus.
fn begun(app: &mut DiacraftApp, ctx: &Context, minimized: bool, token: Option<&str>, window: &Tokens) -> Vec<ViewportCommand> {
    let now = app.clock().now();
    frame(ctx, false, minimized, |ctx| app.opening.front = Some(ToTheFront::begin(ctx, window, token.map(str::to_owned), now)))
}

#[test]
fn a_window_asks_for_the_focus_and_a_minimised_one_is_shown_first() {
    let (mut app, _) = an_app();
    let (ctx, window) = (a_context(), Tokens::default());
    assert_eq!(begun(&mut app, &ctx, false, None, &window), [ViewportCommand::Focus]);
    assert_eq!(begun(&mut app, &ctx, true, Some("from the other start"), &window), [ViewportCommand::Minimized(false), ViewportCommand::Focus]);
    assert_eq!(*window.0.borrow(), ["from the other start"], "the token goes to the window once, and only when there is one");
}

#[test]
fn a_window_that_gets_the_focus_asks_for_no_attention() {
    let (mut app, clock) = an_app();
    let ctx = a_context();
    begun(&mut app, &ctx, false, None, &Tokens::default());
    clock.advance(GRACE);
    assert_eq!(frame(&ctx, true, false, |ctx| app.advance_to_the_front(ctx)), NOTHING);
    assert_eq!(app.opening.front, None);
    assert_eq!(frame(&ctx, false, false, |ctx| app.advance_to_the_front(ctx)), NOTHING, "a person who goes elsewhere later is left alone");
}

#[test]
fn a_window_the_system_leaves_behind_asks_for_attention_until_the_person_comes() {
    let (mut app, clock) = an_app();
    let ctx = a_context();
    begun(&mut app, &ctx, false, None, &Tokens::default());
    clock.advance(GRACE - Duration::from_millis(1));
    assert_eq!(frame(&ctx, false, false, |ctx| app.advance_to_the_front(ctx)), NOTHING, "the system has a moment");
    clock.advance(Duration::from_millis(1));
    let asks = [ViewportCommand::RequestUserAttention(UserAttentionType::Informational)];
    assert_eq!(frame(&ctx, false, false, |ctx| app.advance_to_the_front(ctx)), asks);
    clock.advance(GRACE);
    assert_eq!(frame(&ctx, false, false, |ctx| app.advance_to_the_front(ctx)), NOTHING, "it asks once");
    let ends = [ViewportCommand::RequestUserAttention(UserAttentionType::Reset)];
    assert_eq!(frame(&ctx, true, false, |ctx| app.advance_to_the_front(ctx)), ends);
    assert_eq!(app.opening.front, None);
}
