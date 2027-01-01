//! What ends the text box as it stands: Tab and Shift+Tab in a cell of a table, Escape with no menu open, Ctrl+Enter, and the plain Enter while "Pressing ENTER commits shape text" is on. The
//! box asks it of the keys of its frame, and the input of a frame asks it where to cut itself, before the box reads (`host/typed_keys.rs`).

use egui::{Context, Event, Key, Modifiers, Rect};

use super::super::enter_ends::{input_method_has, was_composing};
use crate::app::DiacraftApp;
use crate::host::typed_keys::{Cut, is_modifier_key, is_read, next_stroke};
use crate::ribbon::keytips::is_alt;

/// Which keys end the box that is open, and where it stands.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Ends {
    cell: bool,
    escape: bool,
    enter: bool,
    at: Option<Rect>,
    /// The box has not been drawn.
    fresh: bool,
}

/// A key that ends the box.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::edit::typing) enum EndKey {
    NextCell,
    CellBefore,
    Escape,
    CommandEnter,
    Enter,
}

impl Ends {
    /// What the press of a key in `event` does to the box, if it ends it.
    fn key(&self, event: &Event) -> Option<EndKey> {
        let Event::Key { key, pressed: true, modifiers, .. } = event else { return None };
        match key {
            Key::Tab if self.cell && modifiers.matches_exact(Modifiers::SHIFT) => Some(EndKey::CellBefore),
            Key::Tab if self.cell && modifiers.matches_exact(Modifiers::NONE) => Some(EndKey::NextCell),
            Key::Escape if self.escape && modifiers.matches_logically(Modifiers::NONE) => Some(EndKey::Escape),
            Key::Enter if modifiers.matches_exact(Modifiers::COMMAND) => Some(EndKey::CommandEnter),
            Key::Enter if self.enter && modifiers.matches_exact(Modifiers::NONE) => Some(EndKey::Enter),
            _ => None,
        }
    }

    /// Takes every press that ends the box with a key `wanted` names out of the frame's input. → the first of them.
    pub(in crate::edit::typing) fn take(&self, ctx: &Context, wanted: fn(EndKey) -> bool) -> Option<EndKey> {
        ctx.input_mut(|input| {
            let mut first = None;
            input.events.retain(|event| match self.key(event).filter(|key| wanted(*key)) {
                Some(key) => {
                    first.get_or_insert(key);
                    false
                }
                None => true,
            });
            first
        })
    }

    /// Whether `event` ends the box or may: a key that ends it, a key of the window whose command does (`by_command`), Alt, which shows the KeyTips, and a press off the box.
    fn may_end(&self, event: &Event, by_command: &impl Fn(&Event) -> bool) -> bool {
        self.key(event).is_some()
            || match event {
                Event::Key { key, pressed: true, .. } => is_alt(*key) || by_command(event),
                Event::PointerButton { pos, pressed: true, .. } => !self.at.is_some_and(|rect| rect.contains(*pos)),
                _ => false,
            }
    }

    /// Where `events` are cut for the box: before what may end it, so that it reads what stands before, and where that comes first, after it, so that what stands after goes where it would.
    /// `awaited`: a frame was given for the box to be drawn.
    pub(crate) fn cut(&self, events: &[Event], awaited: bool, by_command: impl Fn(&Event) -> bool) -> Cut {
        // The pointer's presses of a frame with touches are a finger's, and go with them.
        let touched = events.iter().any(|event| matches!(event, Event::Touch { .. }));
        let cuts = |at: usize, event: &Event| {
            // Alt shows the KeyTips, which end the edit: a modifier's press cuts only where something was typed before it.
            let typed_before = || events.iter().take(at).any(is_read);
            self.may_end(event, &by_command) && !(touched && matches!(event, Event::PointerButton { .. })) && (!is_modifier(event) || typed_before())
        };
        let Some((end, ending)) = events.iter().enumerate().find(|(at, event)| cuts(*at, event)) else { return Cut::All };
        if events.iter().take(end).any(is_read) {
            return Cut::Before(end);
        }
        // A box that has not been drawn has no keyboard yet for the Tab or the Enter.
        if self.fresh && !awaited && matches!(self.key(ending), Some(EndKey::NextCell | EndKey::CellBefore | EndKey::Enter)) {
            return Cut::FirstDraw(end);
        }
        next_stroke(events, end).map_or(Cut::All, Cut::Before)
    }
}

impl DiacraftApp {
    /// The keys that end the open box. `held`: a menu or the mini toolbar has Escape and the plain Enter, though a strip that came by itself leaves Enter to the box. `keyboard`: the box
    /// has the keyboard. `composing`: the Enter is an input method's.
    pub(in crate::edit::typing) fn box_ends(&self, held: bool, keyboard: bool, composing: bool) -> Ends {
        let enter = keyboard && (!held || self.mini_is_quiet()) && !composing && self.enter_ends_text();
        Ends { cell: keyboard && self.is_cell_box(), escape: !held && !self.painter_words_on(), enter, at: None, fresh: false }
    }

    /// What ends the box for the events of a frame that is not yet drawn, as the window stands: `None` with no box that reads keys.
    pub(crate) fn box_ends_ahead(&self, ctx: &Context, events: &[Event]) -> Option<Ends> {
        if self.is_modal_open() {
            return None;
        }
        let editing = self.ui.edit.text.as_ref().filter(|editing| !editing.review)?;
        // A box that has not been drawn takes the keyboard when it is.
        let keyboard = editing.fresh || ctx.memory(|memory| memory.focused()) == self.text_box_field();
        let held = self.menu_open(ctx) || (self.mini_open(ctx) && !self.mini_ends_with_the_box(ctx));
        let composing = input_method_has(was_composing(ctx, editing.fresh), events);
        Some(Ends { at: editing.rect, fresh: editing.fresh, ..self.box_ends(held, keyboard, composing) })
    }
}

fn is_modifier(event: &Event) -> bool {
    matches!(event, Event::Key { key, .. } if is_modifier_key(*key))
}
