//! The keys that end the text being typed on the page: Ctrl+Enter (Command+Enter on a Mac) always, and Enter on its own while "Pressing ENTER commits shape text" is on (File,
//! Options, Advanced). Shift+Enter stays the box's: it starts a new line. An input method that composes a word keeps its Enter.

use egui::{Context, Event, Id, ImeEvent, Key, Modifiers, PointerButton};

use crate::app::DiacraftApp;
use crate::commands::shortcuts::consume_exact;

impl DiacraftApp {
    /// Takes the key that ends the text, if one was pressed, before the box sees the keys; true if one was. `held`: a menu or the mini toolbar is open and has the plain
    /// Enter. `fresh`: the box has not been drawn yet.
    pub(super) fn takes_ending_key(&mut self, ctx: &Context, held: bool, fresh: bool) -> bool {
        let composing = composing(ctx, fresh);
        if ctx.input_mut(|i| consume_exact(i, Modifiers::COMMAND, Key::Enter)) {
            return true;
        }
        // The plain Enter is the text's only while the text's box has the keyboard: a box of the ribbon or of a pane gives the keyboard up in the frame it takes its Enter.
        let typed_here = ctx.memory(|memory| memory.focused()) == self.text_box_field();
        self.enter_ends_text() && !held && !composing && typed_here && ctx.input_mut(|i| consume_exact(i, Modifiers::NONE, Key::Enter))
    }
}

/// Whether an input method was composing a word in the box as the frame began, or gives words in it: the Enter of such a frame is the input method's. The state is kept in
/// egui's memory, and a box that has not been drawn has none.
fn composing(ctx: &Context, fresh: bool) -> bool {
    let key = Id::unique("text_box_composing");
    let was = !fresh && ctx.data(|data| data.get_temp::<bool>(key).unwrap_or(false));
    let (open, words) = ctx.input(|i| follow_composition(was, &i.events));
    ctx.data_mut(|data| data.insert_temp(key, open));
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
