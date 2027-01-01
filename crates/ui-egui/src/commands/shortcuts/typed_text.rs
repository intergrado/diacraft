//! Whether what a key press brought is text a person typed, and the chords the window matches exactly.

use egui::os::OperatingSystem;
use egui::{Event, InputState, Key, Modifiers};

/// Whether an event is text a person typed: the characters a key typed (`Event::Text`, which is how AltGr's and a dead key's arrive), and no control character.
fn is_typed_text(event: &Event) -> bool {
    matches!(event, Event::Text(text) if !text.is_empty() && !text.chars().any(char::is_control))
}

/// **A press that typed a character is the text's**. With AltGr many layouts type characters (€ and @ on the German and others, ł on the Czech, Hungarian and Slovak, ś, ą and ż on the Polish), and the
/// press can arrive with Ctrl and Alt held together (in a browser on Windows, and as Ctrl with the left Alt key on a Windows desktop, whose text the pinned egui fork's E22 keeps; the AltGr key itself arrives on
/// a Windows desktop with no modifier, and on Linux AltGr is neither Ctrl nor Alt), so a frame that holds typed text (`Event::Text`) holds the key press that typed it, with Ctrl and Alt in it. **Such a press is taken out of the frame's events
/// before anything reads them**: no Ctrl+key command of the window runs for it (it is no Ctrl+K, Ctrl+S or Ctrl+Z of anyone's), and egui's own text box does not read it as one of its Ctrl keys either
/// (Ctrl+K cuts the rest of the line, Ctrl+U the line before the caret), so the text arrives alone, in a shape's text, the Shape Data and dialog fields, and the ShapeSheet's cell editor and bar.
/// A press with Command and Option on a Mac types no text, and in a frame with none is left to its shortcut.
pub(crate) fn let_typed_text_win(ctx: &egui::Context) {
    ctx.input_mut(|i| {
        if !i.events.iter().any(is_typed_text) {
            return;
        }
        i.events.retain(|e| {
            !matches!(e, Event::Key { pressed: true, modifiers, .. } if modifiers.alt && (modifiers.ctrl || modifiers.command || modifiers.mac_cmd))
        });
    });
}

/// Whether the text a key typed with `modifiers` held is a character the person typed, and not what a chord leaves behind (a system may send the `k` of Ctrl+K as text). **Off a Mac** that is a press with
/// no Ctrl and no Alt (which is how the AltGr key arrives on a Windows desktop), and Ctrl and Alt together (AltGr in a browser on Windows, which types a character on many layouts); Ctrl alone and Alt alone are the window's keys. **On a Mac** Option types characters (å, a dead key's accent),
/// with or without Shift, so it is the text's too; Command and Control make a chord.
pub fn types_text(os: OperatingSystem, modifiers: &Modifiers) -> bool {
    let chord = modifiers.ctrl || modifiers.command || modifiers.mac_cmd;
    if os == OperatingSystem::Mac { !chord } else { modifiers.alt == chord }
}

/// egui's `consume_key` with the modifiers matched exactly, for the chords the window runs outside its table of keys (Ctrl+Enter, Ctrl+Home): egui's own match lets an extra Alt or Shift stand, and
/// Ctrl and Alt together can be AltGr (see [`let_typed_text_win`]).
pub(crate) fn consume_exact(i: &mut InputState, modifiers: Modifiers, key: Key) -> bool {
    let mut found = false;
    i.events.retain(|e| {
        let hit = matches!(e, Event::Key { key: k, pressed: true, modifiers: m, .. } if *k == key && m.matches_exact(modifiers));
        found |= hit;
        !hit
    });
    found
}
