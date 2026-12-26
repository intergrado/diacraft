//! The presses of Subscript and Superscript in a text that is edited, and of the keypad's plus, which stays Zoom In there.

use egui::os::OperatingSystem;
use egui::{Context, Event, Key, KeyboardShortcut, Modifiers};

use super::{modifier_word, parse, press_matches};

/// Whether a press of `key` at the place `physical` on the keyboard (`None` where the event has none) is `shortcut`, a key of the text: `Cmd+=`
/// (Subscript) or `Cmd+Shift+=` (Superscript).
///
/// `+` is Superscript (a US layout types Shift and `=` as `+`), and so is `=` with Shift on the key of `=`. `=` with Shift on another key is how a layout
/// types `=` (the German and the Portuguese: Shift and 0), so that press is Subscript. The keypad's plus is neither: it zooms ([`take_keypad_zoom`]).
pub(super) fn text_press(os: OperatingSystem, shortcut: &KeyboardShortcut, key: Key, physical: Option<Key>, modifiers: Modifiers) -> bool {
    let (command, control, shift, alt) = modifier_word(os, modifiers);
    let (wanted_command, wanted_control, wanted_shift, wanted_alt) = modifier_word(os, shortcut.modifiers);
    if shortcut.logical_key != Key::Equals
        || physical == Some(Key::NumpadAdd)
        || (command, control, alt) != (wanted_command, wanted_control, wanted_alt)
    {
        return false;
    }
    let own_key = physical.is_none_or(|place| place == Key::Equals);
    if wanted_shift { key == Key::Plus || (key == Key::Equals && shift && own_key) } else { key == Key::Equals && (!shift || !own_key) }
}

/// Takes the presses of the keypad's plus with the command key out of the frame, and says whether there was one.
pub(super) fn take_keypad_zoom(ctx: &Context) -> bool {
    // Before the input is borrowed: `Context::os` reads the context, which `input_mut` holds.
    let os = ctx.os();
    let Some(zoom_in) = parse("Cmd+Plus") else { return false };
    ctx.input_mut(|i| {
        let mut found = false;
        i.events.retain(|e| {
            let Event::Key { key, physical_key: Some(Key::NumpadAdd), pressed: true, modifiers, .. } = e else { return true };
            let hit = press_matches(os, &zoom_in, *key, *modifiers);
            found |= hit;
            !hit
        });
        found
    })
}
