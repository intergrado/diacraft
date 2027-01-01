//! The keys typed in the frame of the key or the press that ends the text box: what stands before it goes into the box first, then it, then what stands after it, as if each came in a frame of its own.
//! A field of the window that has the keyboard is left by Tab or Enter in the same way.
//!
//! A frame on a large page or a slow machine takes long enough for letters, Tab and more letters to arrive in it. The box ends on Tab before it reads the frame's letters, so they would be
//! lost. What waits keeps its order and goes in front of what the next frame brings. Only what the box and the window read waits: a pointer's move, a touch and the window's focus go at
//! once. A close of the window waits for the keys, so that the question about unsaved changes sees them.

use egui::{Context, Event, ImeEvent, Key, RawInput, ViewportEvent, ViewportInfo};

use crate::app::DiacraftApp;
use crate::ribbon::keytips::{is_alt, is_other_modifier};

/// The most events a frame's input may hold and still be cut: a flood of input is given as it comes.
const MAX_CUT: usize = 4096;

/// What is left of the typed input for the frames to come.
#[derive(Default)]
pub(crate) struct TypedKeys {
    pub(crate) held: Vec<Event>,
    /// Some of what waits is the control channel's: the frames that read it run under the automation roots.
    confined: bool,
    /// The number of passes egui had run when the last input was cut, and how many events were left in that input.
    cut_at: (u64, usize),
    /// A frame was given for a box that has not been drawn: it is not waited for again.
    awaited: bool,
    /// A close of the window waits for the keys.
    close: bool,
}

/// Where a frame's input is cut.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Cut {
    /// The frame is given all of it.
    All,
    /// The events before this place are the frame's, the rest wait.
    Before(usize),
    /// The same, for a box that has not been drawn: it has no keyboard yet for the key at the place.
    FirstDraw(usize),
}

impl TypedKeys {
    /// Whether keys or a close wait for a frame to come.
    pub(crate) fn waiting(&self) -> bool {
        !self.held.is_empty() || self.close
    }
}

impl DiacraftApp {
    /// Leaves in `input` what this frame is given of the keys typed and keeps the rest (`input_split.rs` does so for a drag, and calls this once the control channel's input is in).
    pub(crate) fn hold_typed_keys(&mut self, ctx: &Context, input: &mut RawInput) {
        let pass = ctx.cumulative_pass_nr();
        let keys = &mut self.ui.input_split.typed;
        let held = std::mem::take(&mut keys.held);
        // The same number of passes as at the last cut: no pass read the input cut then (a minimised window hands it back in front of what is new), so what waits follows what was left.
        let unread = keys.cut_at.0 == pass;
        let holding = !held.is_empty();
        let at = if unread && holding { keys.cut_at.1.min(input.events.len()) } else { 0 };
        // A held event of the control channel is read under the automation roots, as in the frame it was sent for.
        self.synthetic_frame |= holding && keys.confined;
        input.events.splice(at..at, held);
        let end = if unread && holding { at } else { self.frame_end(ctx, &input.events, holding) };
        self.keep_after(end, &mut input.events);
        self.ui.input_split.typed.cut_at = (pass, input.events.len());
        self.hold_close_for_keys(input, unread, holding);
        if self.ui.input_split.typed.waiting() {
            ctx.request_repaint();
        }
    }

    /// How many of `events` this frame is given. `holding`: they begin with keys that waited.
    fn frame_end(&mut self, ctx: &Context, events: &[Event], holding: bool) -> usize {
        let awaited = std::mem::take(&mut self.ui.input_split.typed.awaited);
        if events.len() > MAX_CUT {
            return events.len();
        }
        let os = ctx.os();
        let cut = match self.box_ends_ahead(ctx, events) {
            Some(ends) => ends.cut(events, awaited, |event| self.window_key_ends_box(os, event)),
            None if ctx.text_edit_focused() => field_cut(events),
            // With no box the keys that wait go a stroke a frame: one of them may open a box, which is drawn before the next.
            None if holding => first_stroke(events),
            None => Cut::All,
        };
        self.ui.input_split.typed.awaited = matches!(cut, Cut::FirstDraw(_));
        match cut {
            Cut::All => events.len(),
            Cut::Before(end) | Cut::FirstDraw(end) => end,
        }
    }

    /// Keeps what stands at `end` and after it for the frames to come, but for what goes at once.
    fn keep_after(&mut self, end: usize, events: &mut Vec<Event>) {
        let touched = events.iter().any(|event| matches!(event, Event::Touch { .. }));
        let rest = events.split_off(end.min(events.len()));
        let (held, at_once): (Vec<Event>, Vec<Event>) = rest.into_iter().partition(|event| waits(event, touched));
        events.extend(at_once);
        let keys = &mut self.ui.input_split.typed;
        keys.confined = !held.is_empty() && (keys.confined || self.synthetic_frame);
        keys.held = held;
    }

    /// A close of the window waits for the keys typed before it, so that the question about unsaved changes sees them. It is given back once none waits and none is still to be read, or
    /// where no pass reads them (a window that is not on the screen).
    fn hold_close_for_keys(&mut self, input: &mut RawInput, unread: bool, holding: bool) {
        // The close is looked at before the box reads this frame's keys.
        let read_now = (holding || self.ui.edit.editing_text()) && input.events.iter().any(is_read);
        let pending = !unread && (read_now || !self.ui.input_split.typed.held.is_empty());
        let closing = input.viewports.get(&input.viewport_id).is_some_and(ViewportInfo::close_requested);
        let keys = &mut self.ui.input_split.typed;
        if closing && pending {
            if let Some(viewport) = input.viewports.get_mut(&input.viewport_id) {
                viewport.events.retain(|event| *event != ViewportEvent::Close);
            }
            keys.close = true;
        } else if closing {
            keys.close = false;
        } else if keys.close && !pending {
            input.viewports.entry(input.viewport_id).or_default().events.push(ViewportEvent::Close);
            keys.close = false;
        }
    }
}

/// Where the keys are cut for a field of the window that has the keyboard (a page tab's name, a cell of the ShapeSheet, a box of a dialog): before the Tab or the Enter that leaves it, so that
/// it reads what was typed first, and where that key comes first, after it.
fn field_cut(events: &[Event]) -> Cut {
    let leaves = |event: &Event| matches!(event, Event::Key { key: Key::Tab | Key::Enter, pressed: true, .. });
    match events.iter().position(leaves) {
        None => Cut::All,
        Some(end) if events.iter().take(end).any(is_read) => Cut::Before(end),
        Some(end) => next_stroke(events, end).map_or(Cut::All, Cut::Before),
    }
}

/// Where keys that wait are cut with no box open: after the first stroke.
fn first_stroke(events: &[Event]) -> Cut {
    events.iter().position(is_read).and_then(|first| next_stroke(events, first)).map_or(Cut::All, Cut::Before)
}

/// The place of the first stroke after `from`: a press, a paste, or characters that no key's press stands for.
pub(crate) fn next_stroke(events: &[Event], from: usize) -> Option<usize> {
    (from.saturating_add(1)..events.len()).find(|&at| starts_stroke(events, at))
}

/// Whether the event at `at` begins a stroke. The character a key types comes behind its press and is the same stroke; Tab, Enter and Escape type none.
fn starts_stroke(events: &[Event], at: usize) -> bool {
    let typed_by_the_key = matches!(events.get(at), Some(Event::Text(_)))
        && matches!(
            at.checked_sub(1).and_then(|before| events.get(before)),
            Some(Event::Key { key, pressed: true, .. }) if !matches!(key, Key::Tab | Key::Enter | Key::Escape)
        );
    !typed_by_the_key && events.get(at).is_some_and(is_read)
}

/// Whether the box or the window reads `event`: it stands for something a person typed or pressed.
pub(crate) fn is_read(event: &Event) -> bool {
    match event {
        Event::Text(text) => !text.is_empty(),
        Event::Ime(ImeEvent::Preedit { text, .. } | ImeEvent::Commit(text)) => !text.is_empty(),
        Event::Paste(_) | Event::Cut | Event::Copy | Event::Ime(_) => true,
        Event::Key { key, pressed, .. } => *pressed && !is_modifier_key(*key),
        Event::PointerButton { pressed, .. } => *pressed,
        _ => false,
    }
}

/// Whether `key` is Shift, Ctrl, Alt or the system key, whose press is no stroke of its own.
pub(crate) fn is_modifier_key(key: Key) -> bool {
    is_alt(key) || is_other_modifier(key)
}

/// Whether `event` keeps its place behind what waits. `touched`: the frame holds touches, and the pointer's presses are theirs.
fn waits(event: &Event, touched: bool) -> bool {
    match event {
        Event::Key { .. } | Event::Text(_) | Event::Paste(_) | Event::Copy | Event::Cut | Event::Ime(_) | Event::ModifiersChanged(_) => true,
        Event::PointerButton { .. } => !touched,
        _ => false,
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/host/typed_keys/tests.rs"]
mod tests;
