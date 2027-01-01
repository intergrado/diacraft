//! What has the keyboard in a window outside the program's, which decides the keys that go on to the program's window.

use egui::{Context, Event, Key, Modifiers, Popup};

/// What has the keyboard in a window outside the program's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Holder {
    /// Nothing in it. The shortcuts, which are keys with Ctrl or Alt and the function keys, go on. A plain key does not: it would move, delete or type over what is selected in a drawing
    /// that is not in front.
    Nothing,
    /// A button, a list or an open menu, for which the same holds.
    Control,
    /// A text box: its keys are its own, and only the shortcuts that work beside a box go on.
    TextBox,
    /// The program's window, whatever is chosen here: a dialog is open there. Every key goes on.
    Program,
}

impl Holder {
    /// What has the keyboard in the window that is drawn now.
    pub fn of(ctx: &Context) -> Holder {
        if ctx.text_edit_focused() {
            Holder::TextBox
        } else if ctx.memory(|m| m.focused()).is_some() || Popup::is_any_open(ctx) {
            Holder::Control
        } else {
            Holder::Nothing
        }
    }

    /// Whether `event` is for the program's window.
    pub fn hands_on(self, event: &Event) -> bool {
        match (self, event) {
            (Holder::Program, Event::Key { .. } | Event::Text(_)) => true,
            (Holder::TextBox, Event::Key { key, modifiers, .. }) => is_function_key(*key) || (modifiers.command && !edits_text(*key)),
            (Holder::TextBox, _) => false,
            // Shift+F10 opens the menu of the control that has the keyboard.
            (Holder::Control, Event::Key { key: Key::F10, modifiers, .. }) if modifiers.shift => false,
            (_, Event::Key { key, modifiers, .. }) => is_function_key(*key) || is_held(*modifiers),
            (_, Event::Copy | Event::Cut | Event::Paste(_)) => true,
            _ => false,
        }
    }
}

/// Whether Ctrl, Alt or a Mac's Command is held.
fn is_held(modifiers: Modifiers) -> bool {
    modifiers.ctrl || modifiers.command || modifiers.alt
}

/// The keys that edit or walk the text of a box when Ctrl is held.
fn edits_text(key: Key) -> bool {
    matches!(
        key,
        Key::A
            | Key::C
            | Key::V
            | Key::X
            | Key::Y
            | Key::Z
            | Key::Insert
            | Key::Backspace
            | Key::Delete
            | Key::Enter
            | Key::Home
            | Key::End
            | Key::ArrowUp
            | Key::ArrowDown
            | Key::ArrowLeft
            | Key::ArrowRight
    )
}

fn is_function_key(key: Key) -> bool {
    matches!(key, Key::F1 | Key::F2 | Key::F3 | Key::F4 | Key::F5 | Key::F6 | Key::F7 | Key::F8 | Key::F9 | Key::F10 | Key::F11 | Key::F12)
}
