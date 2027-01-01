//! Taking the Enter of a card: the first button that is enabled when no control has the keyboard. The Enter that opened the card is not its
//! answer, a held Enter never answers, and a text box or an input method keeps its Enter.

use egui::{Context, Event, Id, Key, Modifiers};

use super::Card;

/// The Enter of a card, from the frame it opens until it is answered.
pub(super) struct CardEnter {
    /// The card's own id, for the marks of its frame and composition kept in egui's memory.
    id: &'static str,
    /// Whether the card is drawn for the first time: the Enter that opened it is not its answer.
    first: bool,
    /// Whether a text edit had the keyboard when the card was drawn: its Enter is the box's.
    typing: bool,
    /// Whether an input method was composing, or gives words: its Enter is the input method's.
    composing: bool,
}

impl CardEnter {
    /// Starts `card`'s Enter in this frame: marks it drawn, surrenders the keyboard on its first frame, follows the input method and drops the
    /// repeat presses of Enter that a card may not answer.
    pub(super) fn begin(ctx: &Context, card: &Card<'_>, typing: bool) -> CardEnter {
        let frame = frame_key(card.id);
        let pass = ctx.cumulative_pass_nr();
        let first = ctx.data(|data| data.get_temp::<u64>(frame)) != Some(pass.wrapping_sub(1));
        ctx.data_mut(|data| data.insert_temp(frame, pass));
        if first {
            // A control that chose the command keeps no keyboard that Enter would press again.
            ctx.memory_mut(|memory| {
                if let Some(focused) = memory.focused() {
                    memory.surrender_focus(focused);
                }
            });
        }
        let events = ctx.input(|input| input.events.clone());
        let composing = crate::edit::typing::enter_ends::input_method_composes_at(ctx, ime_key(card.id), first, &events);
        if !typing && !composing {
            drop_repeats(ctx);
        }
        CardEnter { id: card.id, first, typing, composing }
    }

    /// The button Enter presses, when no control has the keyboard and the card answers Enter: the first that is enabled. `None` when Enter
    /// does nothing there.
    pub(super) fn answer(&self, ctx: &Context, card: &Card<'_>) -> Option<usize> {
        if self.typing || self.composing || ctx.memory(|memory| memory.focused().is_some()) {
            return None;
        }
        let fresh = take_enter(ctx);
        if self.first || !card.enter || !fresh {
            return None;
        }
        card.buttons.iter().position(|(_, _, enabled)| *enabled)
    }

    /// Lets go of the marks this card kept, once it is answered.
    pub(super) fn done(&self, ctx: &Context) {
        ctx.data_mut(|data| {
            data.remove::<u64>(frame_key(self.id));
            data.remove::<bool>(ime_key(self.id));
        });
    }
}

/// The mark of the pass a card was last drawn in.
fn frame_key(id: &'static str) -> Id {
    Id::unique(("card_frame", id))
}

/// The mark of a card's input-method composition.
fn ime_key(id: &'static str) -> Id {
    Id::unique(("card_ime", id))
}

/// Whether `event` presses an Enter key (the main block's or the number block's) with no command key held. → whether it is a key's repeat.
fn enter_press(event: &Event) -> Option<bool> {
    match event {
        Event::Key { key, pressed: true, repeat, modifiers, .. }
            if matches!(key, Key::Enter | Key::NumpadEnter) && modifiers.matches_logically(Modifiers::NONE) =>
        {
            Some(*repeat)
        }
        _ => None,
    }
}

/// Drops the repeat presses of Enter from the frame's input.
fn drop_repeats(ctx: &Context) {
    ctx.input_mut(|input| input.events.retain(|event| enter_press(event) != Some(true)));
}

/// Takes every press of Enter from the frame's input. → whether a fresh press, and not a key's repeat, was there.
fn take_enter(ctx: &Context) -> bool {
    let mut fresh = false;
    ctx.input_mut(|input| {
        input.events.retain(|event| match enter_press(event) {
            Some(repeat) => {
                fresh |= !repeat;
                false
            }
            None => true,
        });
    });
    fresh
}
