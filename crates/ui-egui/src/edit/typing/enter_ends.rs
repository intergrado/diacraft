//! The keys that end the text being typed on the page: Escape with no menu open, Ctrl+Enter (Command+Enter on a Mac) always, and Enter on its own while "Pressing ENTER commits shape text" is on (File,
//! Options, Advanced). Shift+Enter stays the box's: it starts a new line. An input method that composes a word keeps its Enter.

use egui::{Context, Event, Id, ImeEvent, PointerButton};

use super::text::ending::EndKey;
use crate::app::DiacraftApp;

impl DiacraftApp {
    /// Takes the key that ends the text, if one was pressed, before the box sees the keys; true if one was. `held`: a menu or the mini toolbar is open and has Escape and the
    /// plain Enter. `fresh`: the box has not been drawn yet.
    pub(super) fn takes_ending_key(&mut self, ctx: &Context, held: bool, fresh: bool) -> bool {
        // The Format Painter over the words has Escape first.
        if self.painter_takes_escape(ctx) {
            return false;
        }
        // A strip under which the painter painted ends with the box, and does not keep Escape from it.
        let held = self.ui.menu_was_open || (held && !self.mini_ends_with_the_box(ctx));
        let composing = composing(ctx, fresh);
        // The plain Enter is the text's only while the text's box has the keyboard: a box of the ribbon or of a pane gives the keyboard up in the frame it takes its Enter.
        let typed_here = ctx.memory(|memory| memory.focused()) == self.text_box_field();
        let ends = self.box_ends(held, typed_here, composing);
        ends.take(ctx, |key| matches!(key, EndKey::Escape | EndKey::CommandEnter | EndKey::Enter)).is_some()
    }
}

/// Whether an input method was composing a word in the box as the frame began, or gives words in it: the Enter of such a frame is the input method's. The state is kept in
/// egui's memory, and a box that has not been drawn has none.
fn composing(ctx: &Context, fresh: bool) -> bool {
    let was = was_composing(ctx, fresh);
    let (open, words) = ctx.input(|i| follow_composition(was, &i.events));
    ctx.data_mut(|data| data.insert_temp(composing_key(), open));
    was || words
}

fn composing_key() -> Id {
    Id::unique("text_box_composing")
}

/// Whether a composition was open in the box as the frame began.
pub(super) fn was_composing(ctx: &Context, fresh: bool) -> bool {
    !fresh && ctx.data(|data| data.get_temp::<bool>(composing_key()).unwrap_or(false))
}

/// Whether the Enter of a frame with `events`, begun with a composition open or not, is the input method's: one was open, or the frame gives words in it.
pub(super) fn input_method_has(was: bool, events: &[Event]) -> bool {
    was || follow_composition(was, events).1
}

/// Whether an input method was composing under `at` as the frame began, or gives words in this frame's `events`; records whether it is open
/// after them under `at`. `fresh` says that nothing was drawn under `at` before: a box or card that has just appeared has no composition.
pub(crate) fn input_method_composes_at(ctx: &Context, at: Id, fresh: bool, events: &[Event]) -> bool {
    let was = !fresh && ctx.data(|data| data.get_temp::<bool>(at).unwrap_or(false));
    let (open, words) = follow_composition(was, events);
    ctx.data_mut(|data| data.insert_temp(at, open));
    was || words
}

/// Whether a composition is open after the events of a frame that began with `open`, and whether one of them gave it words.
fn follow_composition(open: bool, events: &[Event]) -> (bool, bool) {
    events.iter().fold((open, false), |(open, words), event| match event {
        Event::Ime(ImeEvent::Preedit { text, .. }) => (!text.is_empty(), words || !text.is_empty()),
        Event::Ime(ImeEvent::Commit(text)) => (false, words || !text.is_empty()),
        // A press, in the box or away from it, ends the composition.
        Event::PointerButton { button: PointerButton::Primary, pressed: true, .. } => (false, words),
        _ => (open, words),
    })
}
