//! The window's shortcuts as a frame's input meets them: the match of one press, by which the keys run, and which the cut of the input (`host/typed_keys.rs`) asks before they do.

use egui::os::OperatingSystem;
use egui::{Context, Event, Key, KeyboardShortcut};

use super::{KeyPlace, press_matches, shortcuts_for, text_press};
use crate::app::DiacraftApp;
use crate::commands::ends_text_edit;

impl DiacraftApp {
    /// Whether `event` is a key of the window whose command ends the open text box before it does its own work: a command on files, one that sends the typed text first, one that
    /// changes the drawing, and the search key, which takes the keyboard. A key of the box's own (Ctrl+A, Ctrl+Home, Copy) is none of them.
    pub(crate) fn window_key_ends_box(&self, os: OperatingSystem, event: &Event) -> bool {
        shortcuts_for(os, self.in_browser()).iter().any(|binding| {
            let id = binding.id;
            let leaves = id.starts_with("file.") || matches!(id, "app.closeWindow" | "window.openView" | "window.search");
            let sends = || binding.place.allows(true, false) && ends_text_edit(id) && !self.acts_on_the_box_text(id);
            (leaves || self.runs_over_the_editor(id) || sends()) && hits(os, &binding.shortcut, binding.place, event)
        })
    }
}

/// Whether `event` is a press of `shortcut`, a key of `place`. **A key the layout types with Shift held** (`>` on the full stop's key, `<` on the comma's) comes from the desktop as the symbol,
/// which egui has no key for, with the physical key beside it: the physical key stands in.
pub(super) fn hits(os: OperatingSystem, shortcut: &KeyboardShortcut, place: KeyPlace, event: &Event) -> bool {
    let Event::Key { key, physical_key, pressed: true, modifiers, .. } = event else { return false };
    // A key of a text is matched by where on the keyboard it was typed too.
    if place == KeyPlace::Text {
        return text_press(os, shortcut, *key, *physical_key, *modifiers);
    }
    let by_position = matches!(shortcut.logical_key, Key::Period | Key::Comma);
    press_matches(os, shortcut, *key, *modifiers)
        || (by_position && *physical_key == Some(shortcut.logical_key) && press_matches(os, shortcut, shortcut.logical_key, *modifiers))
}

/// Whether `shortcut` was pressed in this frame, and takes the press: **the press must be the shortcut's exactly** ([`press_matches`]), and every such press of the frame is taken, so that nothing
/// else reads it (`shortcuts/box_ending.rs` says what a press is).
pub(super) fn pressed(ctx: &Context, shortcut: &KeyboardShortcut, place: KeyPlace) -> bool {
    // Before the input is borrowed: `Context::os` reads the context, which `input_mut` holds.
    let os = ctx.os();
    ctx.input_mut(|i| {
        let mut found = false;
        i.events.retain(|e| {
            let hit = hits(os, shortcut, place, e);
            found |= hit;
            !hit
        });
        found
    })
}
