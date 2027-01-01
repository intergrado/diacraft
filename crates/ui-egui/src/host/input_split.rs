//! A press, a drag and a release that reach the window in one frame are given to egui a frame at a time: the press, the moves, then the release. What
//! a person does after a release (a key, text, a paste, a copy, a cut, a change of the keys held) waits for the frame after it.
//!
//! A frame on a large page or a slow machine takes long enough for a whole drag to arrive in it, and egui and the drawing then see one place of the
//! pointer for the press and the release. It takes long enough for the release and a key to arrive together too, and the window reads its keys before
//! the drawing ends the drag: Save would write the drawing without the move. What waits keeps its order and goes in front of what the next frame
//! brings. A press and release with no move farther than a click allows stay in one frame, and so do the clicks of a double click.

use egui::{Context, Event, ImeEvent, PointerButton, Pos2, RawInput, ViewportInfo};

use super::typed_keys::{TypedKeys, is_read};
use crate::app::DiacraftApp;

/// The most events a frame's input may hold and still be cut: a flood of input is given as it comes, and not kept.
const MAX_HELD: usize = 4096;

/// The most frames in a row in which a release leaves what follows it behind: after them all that waits goes at once.
const MAX_PARTED: u8 = 8;

/// What is left of the input for the frames to come.
#[derive(Default)]
pub(crate) struct InputSplit {
    /// The events that wait, in their order.
    held: Vec<Event>,
    /// The button of a drag whose press was given and whose release waits behind its moves.
    dragging: Option<PointerButton>,
    /// The number of passes egui had run when the last input was cut, and how many events were left in that input.
    cut_at: (u64, usize),
    /// The frames in a row in which something was left behind a release.
    parted: u8,
    /// Where a button was pressed that is down as of the last pass and has not moved far enough to be a drag: its release is a click.
    clicking: Option<Pos2>,
    /// What waits of the keys typed round the key that ends a text box (`typed_keys.rs`).
    pub(crate) typed: TypedKeys,
}

/// The first drag that is whole in a frame's input.
struct Drag {
    /// Where its press is.
    press: usize,
    button: PointerButton,
    /// Whether a button was let go before the press, in the same input.
    after_release: bool,
}

/// A button that is down while the events are read.
struct Down {
    button: PointerButton,
    press: usize,
    from: Pos2,
    moved: bool,
    after_release: bool,
}

impl InputSplit {
    /// Whether events wait for a frame to come.
    pub(crate) fn waiting(&self) -> bool {
        !self.held.is_empty() || self.typed.waiting()
    }

    /// Leaves in `events` what this frame is given and keeps the rest. A move farther than `click_dist` points from its press makes a drag.
    ///
    /// `pass` is the number of passes egui has run. The same number as at the last cut says that no pass read the input cut then (a minimised window
    /// hands it back with what is new in front of the next frame), so what waits follows what was left in it.
    ///
    /// `at_once` says that nothing may wait: the input holds events of the control channel that no pass has read (`synthetic_frame`), for an event
    /// that waits reaches a later frame, which is not under the automation roots, or the window closes or a file was dropped on it.
    fn cut(&mut self, pass: u64, click_dist: f32, at_once: bool, events: &mut Vec<Event>) {
        let held = std::mem::take(&mut self.held);
        let unread = !held.is_empty() && self.cut_at.0 == pass;
        let at = if unread { self.cut_at.1.min(events.len()) } else { 0 };
        events.splice(at..at, held);
        let end = if at_once {
            self.dragging = None;
            events.len()
        } else if unread {
            at
        } else {
            self.share(click_dist, events)
        };
        self.held = events.split_off(end.min(events.len()));
        self.cut_at = (pass, events.len());
    }

    /// How many of `events` this frame is given.
    fn share(&mut self, click_dist: f32, events: &[Event]) -> usize {
        // A window that loses the focus gives out what waits at once.
        if events.len() > MAX_HELD || events.iter().any(|event| matches!(event, Event::WindowFocused(false))) {
            return self.everything(events);
        }
        // What a person does after a release waits for the next frame.
        let limit = release_end(click_dist, self.clicking, events).unwrap_or(events.len());
        let end = self.share_drags(click_dist, events.get(..limit).unwrap_or(events));
        if limit == events.len() {
            self.parted = 0;
        } else if end == limit {
            self.parted = self.parted.saturating_add(1);
            if self.parted > MAX_PARTED {
                return self.everything(events);
            }
        }
        end
    }

    /// All of `events` go to this frame, and nothing is left to wait for.
    fn everything(&mut self, events: &[Event]) -> usize {
        self.dragging = None;
        self.parted = 0;
        events.len()
    }

    /// How many of `events`, which end before what a release holds back, this frame is given: a drag within them is cut into frames.
    fn share_drags(&mut self, click_dist: f32, events: &[Event]) -> usize {
        if let Some(dragged) = self.dragging {
            let release = events.iter().position(|event| matches!(event, Event::PointerButton { button, pressed: false, .. } if *button == dragged));
            if let Some(release) = release {
                // The moves first, and the release on a frame of its own, with what comes after it left for later.
                if events.iter().take(release).any(|event| matches!(event, Event::PointerMoved(_))) {
                    return release;
                }
                self.dragging = None;
                return release.saturating_add(1);
            }
            self.dragging = None;
        }
        match first_drag(click_dist, events) {
            None => events.len(),
            // What was clicked before it has its frame, and the press of the drag starts the next.
            Some(drag) if drag.after_release => drag.press,
            Some(drag) => {
                self.dragging = Some(drag.button);
                drag.press.saturating_add(1)
            }
        }
    }
}

impl DiacraftApp {
    /// The input of this frame: the desktop's own, a drag within one frame cut into frames, then what the control channel queued for it
    /// ([`DiacraftApp::next_input_frame`], which cuts its own), and of it all what the keys that end a text box let through (`typed_keys.rs`).
    pub(crate) fn frame_input(&mut self, ctx: &Context, input: &mut RawInput) {
        let click_dist = ctx.options(|options| options.input_options.max_click_dist);
        // A close of the window or a file dropped on it holds nothing back.
        let leaving = !input.dropped_files.is_empty() || input.viewports.get(&input.viewport_id).is_some_and(ViewportInfo::close_requested);
        self.ui.input_split.clicking = ctx.input(|i| i.pointer.press_origin().filter(|_| !i.pointer.is_decidedly_dragging()));
        self.ui.input_split.cut(ctx.cumulative_pass_nr(), click_dist, self.synthetic_frame || leaving, &mut input.events);
        let events = self.next_input_frame();
        input.events.extend(self.share_input(ctx, events));
        self.hold_typed_keys(ctx, input);
        self.input_ends_glides(&input.events);
    }
}

/// Where `events` end for this frame when what stands after a release of the primary button has to wait: after the first release that a key, text, a
/// paste, a copy, a cut or a change of the keys held follows. Not between the clicks of a double click, which egui tells by the time of the frame.
/// `clicking` is where a button that is down, pressed before `events` and not moved since, was pressed. `None`: nothing waits.
fn release_end(click_dist: f32, clicking: Option<Pos2>, events: &[Event]) -> Option<usize> {
    let mut pressed_at = clicking;
    for (index, event) in events.iter().enumerate() {
        match event {
            Event::PointerButton { pos, button: PointerButton::Primary, pressed: true, .. } => pressed_at = Some(*pos),
            Event::PointerMoved(at) => pressed_at = pressed_at.filter(|from| from.distance(*at) <= click_dist),
            Event::PointerButton { pos, button: PointerButton::Primary, pressed: false, .. } => {
                let clicked = pressed_at.take().is_some_and(|from| from.distance(*pos) <= click_dist);
                let end = index.saturating_add(1);
                let rest = events.get(end..).unwrap_or_default();
                if !rest.iter().any(|next| acts(next) || matches!(next, Event::ModifiersChanged(_))) {
                    return None;
                }
                if !(clicked && clicked_again(click_dist, *pos, rest)) {
                    return Some(end);
                }
            }
            _ => {}
        }
    }
    None
}

/// Whether the next click of a double click at `at` stands in `events` before anything a person does with the keys or the clipboard.
fn clicked_again(click_dist: f32, at: Pos2, events: &[Event]) -> bool {
    let again = |event: &Event| matches!(event, Event::PointerButton { pos, button: PointerButton::Primary, pressed: true, .. } if at.distance(*pos) <= click_dist);
    events.iter().take_while(|event| !acts(event)).any(again)
}

/// Whether `event` is what a person does with the keys or the clipboard: the press of a key (not of Shift, Ctrl or Alt alone), text, an input
/// method's text, Copy, Cut or Paste.
fn acts(event: &Event) -> bool {
    match event {
        Event::PointerButton { .. } => false,
        Event::Ime(ImeEvent::Preedit { text, .. } | ImeEvent::Commit(text)) => !text.is_empty(),
        // An input method that only starts or stops has typed nothing.
        Event::Ime(ime) => matches!(ime, ImeEvent::DeleteSurrounding { .. } | ImeEvent::DeleteSurroundingBytes { .. }),
        _ => is_read(event),
    }
}

/// The first press in `events` whose button is let go later in them, after a move farther than `click_dist` points.
fn first_drag(click_dist: f32, events: &[Event]) -> Option<Drag> {
    // At most one entry for each of egui's buttons.
    let mut down: Vec<Down> = Vec::new();
    let mut released = false;
    for (index, event) in events.iter().enumerate() {
        match event {
            Event::PointerButton { button, pressed: true, pos, .. } => {
                down.retain(|held| held.button != *button);
                down.push(Down { button: *button, press: index, from: *pos, moved: false, after_release: released });
            }
            Event::PointerButton { button, pressed: false, .. } => {
                if let Some(at) = down.iter().position(|held| held.button == *button) {
                    let held = down.swap_remove(at);
                    if held.moved {
                        return Some(Drag { press: held.press, button: held.button, after_release: held.after_release });
                    }
                }
                released = true;
            }
            Event::PointerMoved(at) => down.iter_mut().for_each(|held| held.moved |= held.from.distance(*at) > click_dist),
            _ => {}
        }
    }
    None
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/host/input_split/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../kani-tests/crates/ui-egui/src/host/input_split/kani_proofs.rs"]
mod kani_proofs;
