//! A press, a drag and a release that reach the window in one frame are given to egui a frame at a time: the press, the moves, then the release.
//!
//! A frame on a large page or a slow machine takes long enough for a whole drag to arrive in it, and egui and the drawing then see one place of the
//! pointer for the press and the release. What waits keeps its order and goes in front of what the next frame brings. A press and release with no
//! move farther than a click allows stay in one frame.

use egui::{Context, Event, PointerButton, Pos2, RawInput};

use crate::app::DiacraftApp;

/// The most events a frame's input may hold and still be cut: a flood of input is given as it comes, and not kept.
const MAX_HELD: usize = 4096;

/// What is left of the input for the frames to come.
#[derive(Default)]
pub(crate) struct InputSplit {
    /// The events that wait, in their order.
    held: Vec<Event>,
    /// The button of a drag whose press was given and whose release waits behind its moves.
    dragging: Option<PointerButton>,
    /// The number of passes egui had run when the last input was cut, and how many events were left in that input.
    cut_at: (u64, usize),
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
        !self.held.is_empty()
    }

    /// Leaves in `events` what this frame is given and keeps the rest. A move farther than `click_dist` points from its press makes a drag.
    ///
    /// `pass` is the number of passes egui has run. The same number as at the last cut says that no pass read the input cut then (a minimised window
    /// hands it back with what is new in front of the next frame), so what waits follows what was left in it.
    ///
    /// `confined` says that the input holds events of the control channel that no pass has read (`synthetic_frame`): nothing may wait then, for an
    /// event that waits reaches a later frame, which is not under the automation roots.
    fn cut(&mut self, pass: u64, click_dist: f32, confined: bool, events: &mut Vec<Event>) {
        let held = std::mem::take(&mut self.held);
        let unread = !held.is_empty() && self.cut_at.0 == pass;
        let at = if unread { self.cut_at.1.min(events.len()) } else { 0 };
        events.splice(at..at, held);
        let end = if confined {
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
            self.dragging = None;
            return events.len();
        }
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
    /// ([`DiacraftApp::next_input_frame`], which cuts its own).
    pub(crate) fn frame_input(&mut self, ctx: &Context, input: &mut RawInput) {
        let click_dist = ctx.options(|options| options.input_options.max_click_dist);
        self.ui.input_split.cut(ctx.cumulative_pass_nr(), click_dist, self.synthetic_frame, &mut input.events);
        input.events.extend(self.next_input_frame());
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
