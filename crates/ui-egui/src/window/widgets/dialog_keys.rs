//! Escape in a dialog that may have a list.

use egui::{Context, Key, Modifiers};

/// Whether Escape is the dialog's, and takes the key when it is: **not while a list is open, or was open as the frame began**.
///
/// The question is about the frame's beginning, not the moment: egui closes an open list on Escape as it draws it and leaves the key in the frame's input, so a
/// dialog that looks for an open popup after it was drawn finds none and takes the same Escape. `list_was_open` is the window's answer of the frame
/// (`UiState::menu_was_open`), taken before anything is drawn.
pub(crate) fn take_escape(ctx: &Context, list_was_open: bool) -> bool {
    !list_was_open && !egui::Popup::is_any_open(ctx) && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape))
}
