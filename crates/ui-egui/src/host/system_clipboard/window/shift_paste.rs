//! V with Shift and the command key, and what it asks of a paste (the choice is here alone): on a Mac the plain words into an open text; elsewhere it is
//! Align Text Bottom and pastes nothing.

use egui::os::OperatingSystem;
use egui::{Context, Event, Key, Modifiers};

use crate::app::DiacraftApp;

/// The frames a mark of a plain paste lasts: the key's own, and the one egui answers a request for the paste in.
const PLAIN_LASTS: u64 = 2;

/// What a press of V with Shift and the command key asks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ShiftPaste {
    /// Shift+Command+V on a Mac: the plain words into an open text.
    PlainWords,
    /// Ctrl+Shift+V elsewhere: the ribbon's Align Text Bottom (`shortcuts.rs`), and no paste.
    Align,
}

impl DiacraftApp {
    /// Whether the keys are the open shape text's.
    pub(super) fn open_text_has_the_keys(&self, ctx: &Context) -> bool {
        self.text_box_field().is_some_and(|field| ctx.memory(|m| m.focused()) == Some(field))
    }

    /// Reads this frame's V with Shift before the shortcuts and the open text do. Elsewhere than on a Mac it takes the paste the key raised out of the frame,
    /// the page's own too, where the key aligns. On a Mac it marks the open text's paste plain.
    pub(super) fn read_shift_paste(&mut self, ctx: &Context) {
        let os = ctx.os();
        let in_the_text = self.open_text_has_the_keys(ctx);
        let asked = ctx.input(|i| {
            i.events.iter().find_map(|event| match event {
                Event::Key { key, pressed: true, modifiers, .. } => shift_paste(*key, *modifiers, os),
                _ => None,
            })
        });
        match asked {
            Some(ShiftPaste::Align) if in_the_text || self.drawing_takes_the_clipboard(ctx) => {
                ctx.input_mut(|i| i.events.retain(|event| !matches!(event, Event::Paste(_))));
                self.board.page_paste = false;
            }
            Some(ShiftPaste::PlainWords) if in_the_text => self.board.plain_paste = Some(self.frames),
            _ => {}
        }
    }

    /// Whether the paste the open text just took was asked plain, which it is told once.
    pub(crate) fn take_plain_paste(&mut self) -> bool {
        self.board.plain_paste.take().is_some_and(|at| self.frames.saturating_sub(at) <= PLAIN_LASTS)
    }
}

/// What a press of `key` with `modifiers` on `os` asks of a paste.
pub(super) fn shift_paste(key: Key, modifiers: Modifiers, os: OperatingSystem) -> Option<ShiftPaste> {
    if key != Key::V || !modifiers.command || !modifiers.shift || modifiers.alt {
        return None;
    }
    match os {
        // Control+Command+V is the Mac's key to apply formatting.
        OperatingSystem::Mac => (!modifiers.ctrl).then_some(ShiftPaste::PlainWords),
        _ => Some(ShiftPaste::Align),
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/ui-egui/src/host/system_clipboard/window/shift_paste/tests.rs"]
mod tests;
